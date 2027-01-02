use std::{arch, mem, ptr};

use std::sync::atomic::{AtomicU64, Ordering};

use nix::libc;

use crate::{
    SyscallResult, errno, flags,
    guest::copy,
    handler::{RESTORER, ThreadState, state},
    linux,
};

pub(super) const fn freebsd_signal(signal: i32) -> i32 {
    match signal {
        7 => 10,
        10 => 30,
        12 => 31,
        16 => 23,
        29 => 16,
        17..=22 => signal + 3,
        23 => 16,
        30 => 19,
        31 => 12,
        // Reserve the first application real-time signal for FreeBSD SIGINFO.
        34 => 29,
        35..=64 => signal + 30,
        32..=33 => signal + 31,
        _ => signal,
    }
}

fn linux_signal(signal: i32) -> Option<i32> {
    (1..=64).find(|&host| freebsd_signal(host) == signal)
}

pub fn kill(mut args: [u64; 6]) -> SyscallResult {
    let signal = args[1] as i32;

    if signal != 0 {
        args[1] = linux_signal(signal).ok_or(errno::EINVAL)? as u64;
    }

    unsafe { linux::syscall(libc::SYS_kill, args) }
}

pub(super) fn host_mask(bytes: &[u8]) -> u64 {
    let guest = u128::from_ne_bytes(bytes.try_into().unwrap());
    let mut mask = 0;

    for host in 1..=64 {
        let signal = freebsd_signal(host);

        if guest & (1 << (signal - 1)) != 0 {
            mask |= 1u64 << (host - 1);
        }
    }

    mask & !(1 << (libc::SIGSYS - 1)) & !(1 << (libc::SIGKILL - 1)) & !(1 << (libc::SIGSTOP - 1))
}

fn guest_mask(mask: u64, bytes: &mut [u8]) {
    let mut guest = 0u128;

    for host in 1..=64 {
        if mask & (1 << (host - 1)) != 0 && host != libc::SIGSYS {
            guest |= 1 << (freebsd_signal(host) - 1);
        }
    }

    bytes.copy_from_slice(&guest.to_ne_bytes());
}

fn read_mask(address: u64) -> Result<u64, i32> {
    let mut bytes = [0; 16];
    copy(address, &mut bytes, false)?;
    Ok(host_mask(&bytes))
}

pub fn sigprocmask(args: [u64; 6], mask: &mut libc::sigset_t) -> SyscallResult {
    let [how, set, old, ..] = args;
    // The kernel restores this mask on return from the SIGSYS handler.
    let current = unsafe { &mut *ptr::from_mut(mask).cast::<u64>() };
    let previous = *current;

    if set != 0 {
        let bits = read_mask(set)?;

        *current = match how as i32 {
            1 => previous | bits,
            2 => previous & !bits,
            3 => bits,
            _ => return Err(errno::EINVAL),
        };
    }

    if old != 0 {
        let mut bytes = [0; 16];
        guest_mask(previous, &mut bytes);
        copy(old, &mut bytes, true)?;
    }

    errno::from_linux(0)
}

static FLAGS: [AtomicU64; 65] = [const { AtomicU64::new(0) }; 65];
static HANDLERS: [AtomicU64; 65] = [const { AtomicU64::new(0) }; 65];

// Linux enters with the restorer address at the top of the stack.
// Keep its frame intact so rt_sigreturn can restore the interrupted thread.
arch::global_asm!(
    "guest_signal:",
    "push rbx",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "rdfsbase rbx",
    "movzx r12d, byte ptr gs:[{selector}]",
    "mov edi, edi",
    "lea rax, [rip + {handlers}]",
    "mov r15, [rax + rdi * 8]",
    "mov r14, gs:[{guest_fs}]",
    "cmp r12b, {allow}",
    "je 1f",
    "mov r14, rbx",
    "1:",
    "mov byte ptr gs:[{selector}], {allow}",
    "mov rax, gs:[0]",
    "wrfsbase rax",
    "sub rsp, {size}",
    "mov rcx, rsp",
    "mov r8, r14",
    "mov r9, r12",
    "call {prepare}",
    "mov r13, rax",
    "wrfsbase r14",
    "mov byte ptr gs:[{selector}], {block}",
    "mov edi, [rsp + {info}]",
    "lea rsi, [rsp + {info}]",
    "mov rcx, [rsi + 24]",
    "movzx eax, byte ptr [rsp + {flags}]",
    "test al, 64",
    "jnz 2f",
    "mov esi, [rsi + 8]",
    "2:",
    "mov rdx, rsp",
    "call r15",
    "mov byte ptr gs:[{selector}], {allow}",
    "mov rax, gs:[0]",
    "wrfsbase rax",
    "mov rdi, r13",
    "mov rsi, rsp",
    "call {finish}",
    "mov gs:[{guest_fs}], r14",
    "wrfsbase rbx",
    "mov byte ptr gs:[{selector}], r12b",
    "add rsp, {size}",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop rbx",
    "ret",
    allow = const rustix::thread::SysCallUserDispatchFastSwitch::Allow as u8,
    block = const rustix::thread::SysCallUserDispatchFastSwitch::Block as u8,
    selector = const mem::offset_of!(ThreadState, selector),
    guest_fs = const mem::offset_of!(ThreadState, guest_fs),
    size = const mem::size_of::<SignalFrame>(),
    info = const mem::offset_of!(SignalFrame, info),
    flags = const mem::offset_of!(SignalFrame, flags),
    handlers = sym HANDLERS,
    prepare = sym prepare,
    finish = sym finish,
);

unsafe extern "C" {
    fn guest_signal();
}

// FreeBSD amd64 ucontext_t contains a 16-byte mask, a 800-byte
// mcontext_t and the link, alternate stack, flags and spare fields.
#[repr(C, align(16))]
struct SignalFrame {
    context: [u64; 108],
    info: [u8; 80],
    flags: u64,
}

const REGISTERS: [(usize, i32); 18] = [
    (3, libc::REG_RDI),
    (4, libc::REG_RSI),
    (5, libc::REG_RDX),
    (6, libc::REG_RCX),
    (7, libc::REG_R8),
    (8, libc::REG_R9),
    (9, libc::REG_RAX),
    (10, libc::REG_RBX),
    (11, libc::REG_RBP),
    (12, libc::REG_R10),
    (13, libc::REG_R11),
    (14, libc::REG_R12),
    (15, libc::REG_R13),
    (16, libc::REG_R14),
    (17, libc::REG_R15),
    (22, libc::REG_RIP),
    (24, libc::REG_EFL),
    (25, libc::REG_RSP),
];

extern "C" fn prepare(
    signal: i32,
    info: &libc::siginfo_t,
    host: *mut libc::ucontext_t,
    frame: *mut SignalFrame,
    guest_fs: usize,
    selector: usize,
) -> *mut libc::ucontext_t {
    // A signal can arrive during a host syscall. Expose the interrupted
    // guest registers instead of the host dispatcher’s registers.
    let dispatch_context = state().dispatch_context.load(Ordering::Relaxed);
    let host = if selector == rustix::thread::SysCallUserDispatchFastSwitch::Allow as usize
        && dispatch_context != 0
    {
        dispatch_context as *mut libc::ucontext_t
    } else {
        host
    };
    let uc = unsafe { &*host };
    let mut context = [0; 108];
    let mask = unsafe { *ptr::from_ref(&uc.uc_sigmask).cast::<u64>() };
    guest_mask(mask, &mut context_bytes(&mut context)[..16]);

    for (index, reg) in REGISTERS {
        context[index] = uc.uc_mcontext.gregs[reg as usize] as u64;
    }

    context[2] = (uc.uc_stack.ss_flags & libc::SS_ONSTACK) as u64;
    context[20] = 1;
    context[23] = 0x43;
    context[26] = 0x3b;
    context[27] = 800;
    context[28] = 0x10002;
    context[29] = 0x20002;
    context[94] = guest_fs as u64;
    context[103] = uc.uc_stack.ss_sp as u64;
    context[104] = uc.uc_stack.ss_size as u64;
    context[105] = uc.uc_stack.ss_flags as u64;

    if !uc.uc_mcontext.fpregs.is_null() {
        unsafe {
            ptr::copy_nonoverlapping(
                uc.uc_mcontext.fpregs.cast::<u8>(),
                context_bytes(&mut context)[240..].as_mut_ptr(),
                512,
            );
        }
    }

    let flags = FLAGS[signal as usize].load(Ordering::Acquire);
    unsafe {
        frame.write(SignalFrame {
            context,
            info: guest_info(info),
            flags,
        });
    }
    host
}

fn context_bytes(context: &mut [u64; 108]) -> &mut [u8] {
    unsafe {
        std::slice::from_raw_parts_mut(context.as_mut_ptr().cast(), mem::size_of_val(context))
    }
}

fn restore(host: &mut libc::ucontext_t, context: &mut [u64; 108]) {
    let regs = &mut host.uc_mcontext.gregs;

    for (index, reg) in REGISTERS {
        regs[reg as usize] = context[index] as i64;
    }

    unsafe {
        *ptr::from_mut(&mut host.uc_sigmask).cast::<u64>() =
            host_mask(&context_bytes(context)[..16]);

        if context[28] == 0x10002 && context[29] != 0x20000 && !host.uc_mcontext.fpregs.is_null() {
            ptr::copy_nonoverlapping(
                context_bytes(context)[240..].as_ptr(),
                host.uc_mcontext.fpregs.cast::<u8>(),
                512,
            );
        }
    }
}

extern "C" fn finish(host: &mut libc::ucontext_t, frame: &mut SignalFrame) {
    restore(host, &mut frame.context);
}

pub fn sigreturn(address: u64, uc: &mut libc::ucontext_t) -> Result<(), i32> {
    let mut context = [0; 108];
    copy(address, context_bytes(&mut context), false)?;

    if context[20] as u32 & !0xf != 0 || context[23] & 3 != 3 || context[26] & 3 != 3 {
        return Err(errno::EINVAL);
    }

    if context[28] != 0x10000
        && (context[28] != 0x10002 || !matches!(context[29], 0x20000..=0x20002))
    {
        return Err(errno::EINVAL);
    }

    let flags = uc.uc_mcontext.gregs[libc::REG_EFL as usize] as u64;

    if (flags ^ context[24]) & !0x0005_0dd5 != 0 {
        return Err(errno::EINVAL);
    }

    restore(uc, &mut context);
    Ok(())
}

pub fn sigaction(args: [u64; 6]) -> SyscallResult {
    let [signal, act, old, ..] = args;
    let host = linux_signal(signal as i32).ok_or(errno::EINVAL)?;

    if host == libc::SIGSYS || (act != 0 && matches!(host, libc::SIGKILL | libc::SIGSTOP)) {
        return Err(errno::EINVAL);
    }

    // Linux x86-64 kernel layout is handler, flags, restorer, mask.
    let mut action = [0u64; 4];
    let mut previous = [0u64; 4];
    let slot = &HANDLERS[host as usize];
    let saved = slot.load(Ordering::Acquire);
    let saved_flags = FLAGS[host as usize].load(Ordering::Acquire);

    if act != 0 {
        let mut bytes = [0; 32];
        copy(act, &mut bytes, false)?;
        let target = u64::from_ne_bytes(bytes[..8].try_into().unwrap());
        let flags = u32::from_ne_bytes(bytes[8..12].try_into().unwrap());

        action[0] = target;
        action[1] = flags::sigaction::to_linux(flags)?;
        action[2] = RESTORER.load(Ordering::Relaxed) as u64;
        action[3] = host_mask(&bytes[12..28]);

        if target > 1 {
            slot.store(target, Ordering::Release);
            FLAGS[host as usize].store(flags as u64, Ordering::Release);
            action[0] = guest_signal as *const () as u64;
            action[1] |= libc::SA_SIGINFO as u64;
        }
    }

    let result = unsafe {
        linux::syscall(
            libc::SYS_rt_sigaction,
            [
                host as u64,
                if act == 0 { 0 } else { action.as_ptr() as u64 },
                previous.as_mut_ptr() as u64,
                8,
                0,
                0,
            ],
        )
    };

    if result.is_err() {
        slot.store(saved, Ordering::Release);
        FLAGS[host as usize].store(saved_flags, Ordering::Release);
        return result;
    }

    if old != 0 {
        let mut bytes = [0; 32];
        let handler = if previous[0] == guest_signal as *const () as u64 {
            saved
        } else {
            previous[0]
        };
        bytes[..8].copy_from_slice(&handler.to_ne_bytes());
        let flags = if previous[0] == guest_signal as *const () as u64 {
            saved_flags as u32
        } else {
            flags::sigaction::to_freebsd(previous[1])
        };
        bytes[8..12].copy_from_slice(&flags.to_ne_bytes());
        guest_mask(previous[3], &mut bytes[12..28]);
        copy(old, &mut bytes, true)?;
    }

    result
}

pub fn sigpending(args: [u64; 6]) -> SyscallResult {
    let mut pending = 0u64;
    unsafe {
        linux::syscall(
            libc::SYS_rt_sigpending,
            [ptr::from_mut(&mut pending) as u64, 8, 0, 0, 0, 0],
        )
    }?;

    let mut bytes = [0; 16];
    guest_mask(pending, &mut bytes);
    copy(args[0], &mut bytes, true)
}

pub fn sigsuspend(args: [u64; 6]) -> SyscallResult {
    let mask = read_mask(args[0])?;
    unsafe {
        linux::syscall(
            libc::SYS_rt_sigsuspend,
            [ptr::from_ref(&mask) as u64, 8, 0, 0, 0, 0],
        )
    }
}

pub fn sigaltstack(args: [u64; 6], saved: &mut libc::stack_t) -> SyscallResult {
    let [new, old, ..] = args;
    let mut stack = [0u8; 24];
    let mut previous = [0u8; 24];

    if new != 0 {
        copy(new, &mut stack, false)?;
        if saved.ss_flags & libc::SS_ONSTACK != 0 {
            return Err(libc::EPERM);
        }

        let flags = i32::from_ne_bytes(stack[16..20].try_into().unwrap());
        if flags != 0 && flags != libc::SS_DISABLE {
            return Err(errno::EINVAL);
        }

        if flags == 0 && u64::from_ne_bytes(stack[8..16].try_into().unwrap()) < 2048 {
            return Err(libc::ENOMEM);
        }

        // FreeBSD puts ss_size before ss_flags.
        stack[8..].rotate_left(8);
    }

    unsafe {
        linux::syscall(
            libc::SYS_sigaltstack,
            [
                if new == 0 { 0 } else { stack.as_ptr() as u64 },
                previous.as_mut_ptr() as u64,
                0,
                0,
                0,
                0,
            ],
        )
    }?;

    // rt_sigreturn restores the stack recorded in the SIGSYS frame.
    if new != 0 {
        saved.ss_sp = u64::from_ne_bytes(stack[..8].try_into().unwrap()) as *mut libc::c_void;
        saved.ss_flags = i32::from_ne_bytes(stack[8..12].try_into().unwrap());
        saved.ss_size = u64::from_ne_bytes(stack[16..].try_into().unwrap()) as usize;
    }

    if old != 0 {
        previous[8..].rotate_right(8);
        copy(old, &mut previous, true)?;
    }

    errno::from_linux(0)
}

fn guest_info(info: &libc::siginfo_t) -> [u8; 80] {
    let mut bytes = [0; 80];
    let signal = freebsd_signal(info.si_signo);
    let code = match info.si_code {
        libc::SI_USER => 0x10001,
        libc::SI_QUEUE => 0x10002,
        libc::SI_TIMER => 0x10003,
        libc::SI_ASYNCIO => 0x10004,
        libc::SI_MESGQ => 0x10005,
        libc::SI_TKILL => 0x10007,
        code => code,
    };

    bytes[..4].copy_from_slice(&signal.to_ne_bytes());
    if info.si_errno != 0 {
        bytes[4..8].copy_from_slice(&errno::translate(info.si_errno).to_ne_bytes());
    }
    bytes[8..12].copy_from_slice(&code.to_ne_bytes());

    unsafe {
        if info.si_code > 0 && info.si_signo == libc::SIGCHLD {
            bytes[12..16].copy_from_slice(&info.si_pid().to_ne_bytes());
            bytes[16..20].copy_from_slice(&info.si_uid().to_ne_bytes());
            bytes[20..24].copy_from_slice(&info.si_status().to_ne_bytes());
        } else if info.si_code > 0
            && matches!(
                info.si_signo,
                libc::SIGSEGV | libc::SIGBUS | libc::SIGILL | libc::SIGFPE | libc::SIGTRAP
            )
        {
            bytes[24..32].copy_from_slice(&(info.si_addr() as u64).to_ne_bytes());
        } else if matches!(
            info.si_code,
            libc::SI_USER | libc::SI_QUEUE | libc::SI_TKILL
        ) {
            bytes[12..16].copy_from_slice(&info.si_pid().to_ne_bytes());
            bytes[16..20].copy_from_slice(&info.si_uid().to_ne_bytes());
            if info.si_code == libc::SI_QUEUE {
                bytes[32..40].copy_from_slice(&(info.si_value().sival_ptr as u64).to_ne_bytes());
            }
        }
    }

    bytes
}

fn wait(set: u64, timeout: u64, info: &mut libc::siginfo_t) -> Result<i32, i32> {
    let mask = read_mask(set)?;
    let result = unsafe {
        linux::syscall(
            libc::SYS_rt_sigtimedwait,
            [
                ptr::from_ref(&mask) as u64,
                ptr::from_mut(info) as u64,
                timeout,
                8,
                0,
                0,
            ],
        )
    }?;

    Ok(freebsd_signal(result.rax as i32))
}

pub fn sigwait(args: [u64; 6]) -> SyscallResult {
    let mut info = unsafe { mem::zeroed() };
    let result = wait(args[0], 0, &mut info)
        .and_then(|signal| copy(args[1], &mut signal.to_ne_bytes(), true));

    match result {
        Ok(value) => Ok(value),
        Err(error) => errno::from_linux(error as u64),
    }
}

pub fn sigtimedwait(args: [u64; 6]) -> SyscallResult {
    let mut info = unsafe { mem::zeroed() };
    let signal = wait(args[0], args[2], &mut info)?;

    if args[1] != 0 {
        copy(args[1], &mut guest_info(&info), true)?;
    }

    errno::from_linux(signal as u64)
}
