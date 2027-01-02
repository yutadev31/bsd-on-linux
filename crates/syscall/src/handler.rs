use std::{
    ffi::{c_int, c_void},
    sync::atomic::{AtomicU8, AtomicUsize, Ordering},
};

use nix::{
    libc::{
        self, REG_R8, REG_R9, REG_R10, REG_RAX, REG_RDI, REG_RDX, REG_RSI, siginfo_t, ucontext_t,
    },
    sys::signal::{SaFlags, SigAction, SigHandler, SigSet, Signal, sigaction},
};
use rustix::thread::{SysCallUserDispatchFastSwitch, enable_syscall_user_dispatch};

use crate::{
    Syscall,
    dispatch::{DispatchOutcome, dispatch},
};

#[repr(C)]
pub(super) struct ThreadState {
    host_fs: usize,
    host_stack: AtomicUsize,
    pub(super) selector: AtomicU8,
    pub(super) guest_fs: AtomicUsize,
    pub(super) dispatch_context: AtomicUsize,
}

impl ThreadState {
    pub(super) fn new() -> nix::Result<Self> {
        // Rust installs its own alternate stack for stack overflow handling.
        // Start each guest thread with the FreeBSD default of SS_DISABLE.
        let stack = libc::stack_t {
            ss_sp: std::ptr::null_mut(),
            ss_flags: libc::SS_DISABLE,
            ss_size: 0,
        };
        nix::errno::Errno::result(unsafe { libc::sigaltstack(&stack, std::ptr::null_mut()) })?;

        let host_fs;
        unsafe { std::arch::asm!("rdfsbase {}", out(reg) host_fs) }

        Ok(Self {
            host_fs,
            host_stack: AtomicUsize::new(0),
            selector: AtomicU8::new(0),
            guest_fs: AtomicUsize::new(0),
            dispatch_context: AtomicUsize::new(0),
        })
    }

    pub(super) unsafe fn install(&mut self) {
        unsafe { std::arch::asm!("wrgsbase {}", in(reg) self) }
    }
}

pub(super) fn state() -> &'static ThreadState {
    let ptr: *const ThreadState;
    unsafe {
        std::arch::asm!("rdgsbase {}", out(reg) ptr);
        &*ptr
    }
}

pub(super) fn host_stack() -> usize {
    state().host_stack.load(Ordering::Relaxed)
}

pub fn block_dispatch() {
    state().selector.store(
        SysCallUserDispatchFastSwitch::Block as u8,
        Ordering::Relaxed,
    );
}

// FreeBSD libc can change FS directly. Restore host TLS before entering Rust.
std::arch::global_asm!(
"trampoline:",
"push rbx",
"push r12",
"sub rsp, 8",
"mov r12, gs:[{context}]",
"mov gs:[{context}], rdx",
"rdfsbase rbx",
"mov gs:[{guest_fs}], rbx",
"mov rax, gs:[0]",
"mov byte ptr gs:[{selector}], {allow}",
"wrfsbase rax",
"call {handler}",
"wrfsbase rbx",
"mov byte ptr gs:[{selector}], al",
"cmp qword ptr gs:[{context}], 0",
"je 1f",
"mov gs:[{context}], r12",
"1:",
"add rsp, 8",
"pop r12",
"pop rbx",
"ret",
handler = sym handler,
context = const std::mem::offset_of!(ThreadState, dispatch_context),
selector = const std::mem::offset_of!(ThreadState, selector),
allow = const SysCallUserDispatchFastSwitch::Allow as u8,
guest_fs = const std::mem::offset_of!(ThreadState, guest_fs),
);

unsafe extern "C" {
    fn trampoline(a: i32, b: *mut siginfo_t, c: *mut c_void);
}

pub(super) static RESTORER: AtomicUsize = AtomicUsize::new(0);
static REGION_START: AtomicUsize = AtomicUsize::new(0);
static REGION_SIZE: AtomicUsize = AtomicUsize::new(0);

const REGISTERS: [i32; 6] = [REG_RDI, REG_RSI, REG_RDX, REG_R10, REG_R8, REG_R9];

extern "C" fn handler(_signal: c_int, info: *mut siginfo_t, context: *mut c_void) -> u8 {
    let number = unsafe { (*info).si_syscall() } as u64;
    let mut args = [0; 6];

    let uc = unsafe { &mut *context.cast::<ucontext_t>() };

    for (index, reg) in REGISTERS.iter().enumerate() {
        args[index] = uc.uc_mcontext.gregs[*reg as usize] as u64;
    }

    let syscall = Syscall { number, args };

    let result = match dispatch(syscall, uc) {
        DispatchOutcome::Return(result) => result,
        DispatchOutcome::RestoreContext => {
            // sigreturn bypasses any interrupted host dispatch.
            state().dispatch_context.store(0, Ordering::Relaxed);
            return SysCallUserDispatchFastSwitch::Block as u8;
        }
        DispatchOutcome::ResumeHost { entry, stack } => {
            // Return through sigreturn before resuming the host thread.
            let regs = &mut uc.uc_mcontext.gregs;
            regs[libc::REG_RIP as usize] = entry as *const () as i64;
            regs[libc::REG_RSP as usize] = stack as i64;
            return SysCallUserDispatchFastSwitch::Allow as u8;
        }
    };

    let regs = &mut uc.uc_mcontext.gregs;
    match result {
        Ok(value) => {
            regs[REG_RAX as usize] = value.rax as i64;
            regs[libc::REG_EFL as usize] &= !1;

            if let Some(rdx) = value.rdx {
                regs[REG_RDX as usize] = rdx as i64;
            }
        }
        Err(errno) => {
            regs[REG_RAX as usize] = errno as i64;
            regs[libc::REG_EFL as usize] |= 1;
        }
    }

    SysCallUserDispatchFastSwitch::Block as u8
}

pub fn init_syscall_dispatch(
    page_size: u64,
    stack_top: usize,
    stack_size: usize,
) -> anyhow::Result<()> {
    if unsafe { libc::getauxval(libc::AT_HWCAP2) } & 2 == 0 {
        return Err(anyhow::anyhow!("FSGSBASE is required for guest TLS"));
    }

    unsafe { Box::leak(Box::new(ThreadState::new()?)).install() }

    let sa = SigAction::new(
        SigHandler::SigAction(unsafe {
            std::mem::transmute::<
                unsafe extern "C" fn(i32, *mut siginfo_t, *mut c_void),
                extern "C" fn(i32, *mut siginfo_t, *mut c_void),
            >(trampoline)
        }),
        // A guest signal can interrupt a blocking syscall and issue its own syscalls.
        SaFlags::SA_SIGINFO | SaFlags::SA_NODEFER,
        SigSet::empty(),
    );

    unsafe {
        sigaction(Signal::SIGSYS, &sa)?;
    }

    // execve from the SIGSYS handler preserves the handler's signal mask.
    let mut signals = SigSet::empty();
    signals.add(Signal::SIGSYS);
    signals.thread_unblock()?;

    let restorer = get_signal_restorer()?;

    RESTORER.store(restorer, Ordering::Relaxed);
    crate::PAGE_SIZE.store(page_size, Ordering::Relaxed);
    crate::STACK_TOP.store(stack_top, Ordering::Relaxed);
    crate::STACK_SIZE.store(stack_size, Ordering::Relaxed);

    let page_size = page_size as usize;

    let start = restorer & !(page_size - 1);

    REGION_START.store(start, Ordering::Relaxed);
    REGION_SIZE.store(page_size, Ordering::Release);

    enable_dispatch()?;
    Ok(())
}

// Linux resets syscall user dispatch in the child after fork.
pub fn enable_dispatch() -> rustix::io::Result<()> {
    let size = REGION_SIZE.load(Ordering::Acquire);
    let start = REGION_START.load(Ordering::Relaxed);
    let allowed_region = unsafe { std::slice::from_raw_parts(start as *const u8, size) };

    unsafe { enable_syscall_user_dispatch(&allowed_region, &state().selector) }
}

fn get_signal_restorer() -> anyhow::Result<usize> {
    let mut sa: libc::sigaction = unsafe { std::mem::zeroed() };

    let result = unsafe { libc::sigaction(libc::SIGSYS, std::ptr::null(), &mut sa) };

    if result == -1 {
        return Err(std::io::Error::last_os_error().into());
    }

    let restorer = sa
        .sa_restorer
        .ok_or_else(|| anyhow::anyhow!("Missing signal restorer"))?;

    Ok(restorer as usize)
}
