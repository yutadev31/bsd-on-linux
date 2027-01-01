use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
};

use nix::libc;

use crate::syscall::{
    SyscallResult, dispatch::DispatchOutcome, errno, guest::copy, handler, linux,
};

static LIVE_THREADS: AtomicUsize = AtomicUsize::new(1);

pub fn reset_after_fork() {
    LIVE_THREADS.store(1, Ordering::Relaxed);
}

// Save the host ABI's callee-saved registers on its own stack.
std::arch::global_asm!(
    ".global enter_thread",
    ".global resume",
    "enter_thread:",
    "push rbp",
    "push rbx",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "mov gs:[8], rsp",
    "mov rsp, rdx",
    "wrfsbase rcx",
    "call rsi",
    "lock dec qword ptr [rip + {live_threads}]",
    "mov rsp, gs:[8]",
    "resume:",
    "mov rax, gs:[0]",
    "wrfsbase rax",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop rbx",
    "pop rbp",
    "ret",
    live_threads = sym LIVE_THREADS,
);

unsafe extern "C" {
    fn enter_thread(arg: u64, entry: u64, stack: u64, tls: u64);
    fn resume();
}

pub fn thr_new(args: [u64; 6]) -> SyscallResult {
    let size = args[1] as i32;
    if !(0..=104).contains(&size) {
        return Err(errno::EINVAL);
    }

    let mut bytes = [0; 104];
    copy(args[0], &mut bytes[..size as usize], false)?;
    let field = |offset| u64::from_ne_bytes(bytes[offset..offset + 8].try_into().unwrap());
    let (entry, arg, base, length, tls) = (field(0), field(8), field(16), field(24), field(32));
    let (child, parent) = (field(48), field(56));

    if field(64) as u32 & !2 != 0 || field(72) != 0 {
        return Err(errno::EOPNOTSUPP);
    }

    let stack = base.checked_add(length).ok_or(errno::EINVAL)? & !15;
    let sentinel = stack
        .checked_sub(8)
        .ok_or_else(|| errno::translate(libc::EFAULT))?;
    if entry == 0 || sentinel < base || tls >= 1 << 47 {
        return Err(errno::EINVAL);
    }

    copy(sentinel, &mut [0; 8], true)?;

    let (ready, status) = mpsc::sync_channel(1);

    thread::Builder::new()
        .spawn(move || {
            let mut state = handler::ThreadState::new();
            unsafe { state.install() }

            let setup = || -> SyscallResult {
                let mut signals = nix::sys::signal::SigSet::empty();
                signals.add(nix::sys::signal::Signal::SIGSYS);
                signals
                    .thread_unblock()
                    .map_err(|e| errno::translate(e as i32))?;

                let tid = unsafe { linux::syscall(libc::SYS_gettid, [0; 6]) }?;
                for pointer in [child, parent] {
                    if pointer != 0 {
                        copy(pointer, &mut tid.rax.to_ne_bytes(), true)?;
                    }
                }

                handler::enable_dispatch().map_err(|e| errno::translate(e.raw_os_error()))?;
                Ok(tid)
            };

            let result = setup().map(|_| ());
            if result.is_err() {
                let _ = ready.send(result);
                return;
            }

            LIVE_THREADS.fetch_add(1, Ordering::Relaxed);
            if ready.send(result).is_err() {
                LIVE_THREADS.fetch_sub(1, Ordering::Relaxed);
                return;
            }

            drop(ready);

            handler::block_dispatch();
            unsafe {
                enter_thread(arg, entry, stack, tls);
                if rustix::thread::disable_syscall_user_dispatch().is_err() {
                    libc::_exit(1);
                }
            }
        })
        .map_err(|e| errno::translate(e.raw_os_error().unwrap_or(libc::EAGAIN)))?;

    status.recv().map_err(|_| errno::EIO)??;
    errno::from_linux(0)
}

pub fn exit(address: u64) -> DispatchOutcome {
    if address != 0 && copy(address, &mut 1u64.to_ne_bytes(), true).is_ok() {
        let _ = umtx_op([address, 3, i32::MAX as u64, 0, 0, 0]);
    }

    // Exactly one caller must return to guest code when all threads exit.
    if LIVE_THREADS
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
            (count > 1).then_some(count - 1)
        })
        .is_err()
    {
        return DispatchOutcome::Return(errno::from_linux(0));
    }

    let stack = handler::host_stack();
    if stack == 0 {
        unsafe {
            let _ = linux::syscall(libc::SYS_exit, [0; 6]);
        }
        unreachable!()
    }

    DispatchOutcome::ResumeHost {
        entry: resume,
        stack,
    }
}

pub fn umtx_op(args: [u64; 6]) -> SyscallResult {
    let [address, op, value, size, timeout, ..] = args;
    let private = if matches!(op, 15 | 16) {
        libc::FUTEX_PRIVATE_FLAG
    } else {
        0
    };
    let mut command = match op {
        2 | 11 | 15 => libc::FUTEX_WAIT,
        3 | 16 => libc::FUTEX_WAKE,
        _ => return Err(errno::EOPNOTSUPP),
    };

    if address == 0 {
        return Err(errno::translate(libc::EFAULT));
    }

    if op == 2 {
        let mut word = [0; 8];
        copy(address, &mut word, false)?;
        if u64::from_ne_bytes(word) != value {
            return errno::from_linux(0);
        }
    }

    let mut time = [0; 24];
    let mut deadline = 0;
    if command == libc::FUTEX_WAIT && timeout != 0 {
        let length = match size {
            0 | 16 => 16,
            24.. => 24,
            _ => return Err(errno::EINVAL),
        };

        copy(timeout, &mut time[..length], false)?;
        deadline = time.as_ptr() as u64;
        if length == 24 {
            let flags = u32::from_ne_bytes(time[16..20].try_into().unwrap());
            let clock = u32::from_ne_bytes(time[20..].try_into().unwrap());
            if flags > 1 || !matches!(clock, 0 | 4) {
                return Err(errno::EINVAL);
            }

            if flags == 1 {
                command = libc::FUTEX_WAIT_BITSET;
                if clock == 0 {
                    command |= libc::FUTEX_CLOCK_REALTIME;
                }
            }
        }
    }

    let count = if value as i32 <= 0 && command == libc::FUTEX_WAKE {
        i32::MAX as u64
    } else {
        value as u32 as u64
    };

    let result = unsafe {
        linux::syscall(
            libc::SYS_futex,
            [
                address,
                (command | private) as u64,
                count,
                deadline,
                0,
                u32::MAX as u64,
            ],
        )
    };

    match result {
        Ok(_) | Err(35) => errno::from_linux(0),
        other => other,
    }
}
