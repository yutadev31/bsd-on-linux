use std::{arch, mem, ptr};

use std::sync::atomic::{AtomicU64, Ordering};

use nix::libc;

use crate::{
    SyscallResult, errno,
    guest::copy,
    handler::{RESTORER, ThreadState},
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

    mask & !(1 << (libc::SIGSYS - 1))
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

pub fn sigprocmask(args: [u64; 6], mask: &mut libc::sigset_t) -> SyscallResult {
    let [how, set, old, ..] = args;
    // The kernel restores this mask on return from the SIGSYS handler.
    let current = unsafe { &mut *ptr::from_mut(mask).cast::<u64>() };
    let previous = *current;

    if set != 0 {
        let mut bytes = [0; 16];
        copy(set, &mut bytes, false)?;
        let bits = host_mask(&bytes);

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

static HANDLERS: [AtomicU64; 65] = [const { AtomicU64::new(0) }; 65];

// A signal interrupting host dispatch must run with guest TLS and syscall
// translation enabled. A guest longjmp can bypass the return path entirely.
arch::global_asm!(
    "guest_signal:",
    "mov edi, edi",
    "lea rax, [rip + {handlers}]",
    "mov rax, [rax + rdi * 8]",
    "lea rcx, [rip + {signals}]",
    "movzx edi, byte ptr [rcx + rdi]",
    "cmp byte ptr gs:[{selector}], {allow}",
    "jne 1f",
    "push rbx",
    "rdfsbase rbx",
    "mov rcx, gs:[{guest_fs}]",
    "wrfsbase rcx",
    "mov byte ptr gs:[{selector}], {block}",
    "call rax",
    "mov byte ptr gs:[{selector}], {allow}",
    "wrfsbase rbx",
    "pop rbx",
    "ret",
    "1:",
    "jmp rax",
    allow = const rustix::thread::SysCallUserDispatchFastSwitch::Allow as u8,
    block = const rustix::thread::SysCallUserDispatchFastSwitch::Block as u8,
    selector = const mem::offset_of!(ThreadState, selector),
    guest_fs = const mem::offset_of!(ThreadState, guest_fs),
    handlers = sym HANDLERS,
    signals = sym SIGNALS,
);

unsafe extern "C" {
    fn guest_signal();
}

static SIGNALS: [u8; 65] = {
    let mut signals = [0; 65];
    let mut host = 1;

    while host < signals.len() {
        signals[host] = freebsd_signal(host as i32) as u8;
        host += 1;
    }

    signals
};

const FLAGS: [(u32, i32); 7] = [
    (1, libc::SA_ONSTACK),
    (2, libc::SA_RESTART),
    (4, libc::SA_RESETHAND),
    (8, libc::SA_NOCLDSTOP),
    (16, libc::SA_NODEFER),
    (32, libc::SA_NOCLDWAIT),
    (64, libc::SA_SIGINFO),
];

pub fn sigaction(args: [u64; 6]) -> SyscallResult {
    let [signal, act, old, ..] = args;
    let host = linux_signal(signal as i32).ok_or(errno::EINVAL)?;

    if host == libc::SIGSYS {
        return Err(errno::EINVAL);
    }

    // Linux x86-64 kernel layout is handler, flags, restorer, mask.
    let mut action = [0u64; 4];
    let mut previous = [0u64; 4];
    let slot = &HANDLERS[host as usize];
    let saved = slot.load(Ordering::Acquire);

    if act != 0 {
        let mut bytes = [0; 32];
        copy(act, &mut bytes, false)?;
        let target = u64::from_ne_bytes(bytes[..8].try_into().unwrap());
        let flags = u32::from_ne_bytes(bytes[8..12].try_into().unwrap());

        if flags & !127 != 0 {
            return Err(errno::EINVAL);
        }

        action[0] = target;
        action[1] = 0x04000000;
        action[2] = RESTORER.load(Ordering::Relaxed) as u64;
        action[3] = host_mask(&bytes[12..28]);

        for (guest, linux) in FLAGS {
            if flags & guest != 0 {
                action[1] |= linux as u32 as u64;
            }
        }

        if target > 1 {
            slot.store(target, Ordering::Release);
            action[0] = guest_signal as *const () as u64;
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
        let mut flags = 0;

        for (guest, linux) in FLAGS {
            if previous[1] as i32 & linux != 0 {
                flags |= guest;
            }
        }

        bytes[8..12].copy_from_slice(&flags.to_ne_bytes());
        guest_mask(previous[3], &mut bytes[12..28]);
        copy(old, &mut bytes, true)?;
    }

    result
}
