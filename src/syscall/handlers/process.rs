use nix::libc::{self, SYS_exit_group, SYS_fork, SYS_getrandom};

use crate::{
    loader::stack,
    syscall::{SyscallResult, SyscallReturn, errno, guest::copy, handler, linux},
};

pub fn issetugid() -> SyscallResult {
    Ok(SyscallReturn {
        rax: unsafe { libc::getauxval(libc::AT_SECURE) },
        rdx: None,
    })
}

pub fn fork() -> SyscallResult {
    let mut result = unsafe { linux::syscall(SYS_fork, [0; 6]) }?;

    let is_child = result.rax == 0;

    if is_child {
        super::thread::reset_after_fork();

        if handler::enable_dispatch().is_err() {
            exit([1, 0, 0, 0, 0, 0]);
        }
    }

    result.rdx = Some(u64::from(is_child));
    Ok(result)
}

pub fn wait4(args: [u64; 6]) -> SyscallResult {
    let [pid, status_ptr, options, usage_ptr, ..] = args;
    let flags = crate::flags::wait4::to_linux(options as u32)?;

    let (kind, id) = match pid as i32 {
        -1 => (libc::P_ALL, 0),
        group if group <= 0 => (libc::P_PGID, group.unsigned_abs()),
        child => (libc::P_PID, child as u32),
    };

    // Linux waitid writes a 128-byte siginfo_t and accepts rusage as its fifth argument.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let mut usage = [0u8; 144];
    unsafe {
        linux::syscall(
            libc::SYS_waitid,
            [
                kind as u64,
                id as u64,
                &mut info as *mut libc::siginfo_t as u64,
                flags as u64,
                if usage_ptr == 0 {
                    0
                } else {
                    usage.as_mut_ptr() as u64
                },
                0,
            ],
        )
    }?;

    let child = unsafe { info.si_pid() };
    if child == 0 {
        return errno::from_linux(0);
    }

    if status_ptr != 0 {
        let value = unsafe { info.si_status() };
        let status = match info.si_code {
            libc::CLD_EXITED => value << 8,
            libc::CLD_KILLED => freebsd_signal(value),
            libc::CLD_DUMPED => freebsd_signal(value) | 0x80,
            libc::CLD_STOPPED | libc::CLD_TRAPPED => freebsd_signal(value) << 8 | 0x7f,
            libc::CLD_CONTINUED => 0x13,
            _ => return Err(errno::EIO),
        };

        copy(status_ptr, &mut status.to_ne_bytes(), true)?;
    }

    if usage_ptr != 0 {
        copy(usage_ptr, &mut usage, true)?;
    }

    errno::from_linux(child as u64)
}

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
        32..=64 => signal + 31,
        _ => signal,
    }
}

pub fn exit(args: [u64; 6]) -> ! {
    let _ = unsafe { linux::syscall(SYS_exit_group, args) };
    unreachable!()
}

pub fn thr_self(args: [u64; 6]) -> SyscallResult {
    let tid = unsafe { linux::syscall(libc::SYS_gettid, [0; 6]) }?;
    copy(args[0], &mut tid.rax.to_ne_bytes(), true)
}

pub fn getrlimit(args: [u64; 6]) -> SyscallResult {
    if args[0] != 3 {
        return Err(errno::ENOSYS);
    }

    let size = stack::active_size().to_ne_bytes();
    let mut limits = [0; 16];
    limits[..8].copy_from_slice(&size);
    limits[8..].copy_from_slice(&size);
    copy(args[1], &mut limits, true)
}

pub fn sysctl(args: [u64; 6]) -> SyscallResult {
    if args[1] != 2 || args[4] != 0 {
        return Err(errno::ENOSYS);
    }

    let mut name = [0; 8];
    copy(args[0], &mut name, false)?;
    let domain = i32::from_ne_bytes(name[..4].try_into().unwrap());
    let key = i32::from_ne_bytes(name[4..].try_into().unwrap());

    let mut value = match (domain, key) {
        (1, 33) => stack::active_top().to_ne_bytes().to_vec(),
        (6, 3) => {
            let count = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_CONF) };
            if count <= 0 {
                return Err(errno::EIO);
            }
            (count as i32).to_ne_bytes().to_vec()
        }
        _ => return Err(errno::ENOSYS),
    };

    let mut length = [0; 8];
    copy(args[3], &mut length, false)?;
    let capacity = usize::from_ne_bytes(length);
    copy(args[3], &mut value.len().to_ne_bytes(), true)?;

    if args[2] == 0 {
        return errno::from_linux(0);
    }
    if capacity < value.len() {
        return Err(libc::ENOMEM);
    }

    copy(args[2], &mut value, true)
}

pub fn getrandom(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_getrandom, args) }
}

pub fn getpid(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_getpid, args) }
}

pub fn getppid(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_getppid, args) }
}

pub fn getuid(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_getuid, args) }
}

pub fn geteuid(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_geteuid, args) }
}

pub fn getgid(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_getgid, args) }
}

pub fn getegid(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_getegid, args) }
}

pub fn execve(args: [u64; 6]) -> SyscallResult {
    use std::{ffi::CStr, os::unix::ffi::OsStrExt};

    let [path, argv, envp, ..] = args;
    if argv == 0 {
        return Err(libc::EFAULT);
    }

    let mut bytes = [0; 1024];
    for (offset, byte) in bytes.iter_mut().enumerate() {
        copy(
            path.wrapping_add(offset as u64),
            std::slice::from_mut(byte),
            false,
        )?;
        if *byte == 0 {
            break;
        }
    }

    let name =
        CStr::from_bytes_until_nul(&bytes).map_err(|_| errno::translate(libc::ENAMETOOLONG))?;

    let mut host_args = vec![c"bsdonlinux:execve".as_ptr() as u64, name.as_ptr() as u64];
    // Carry the guest environment in argv so the Linux loader never interprets it.
    let mut append = |mut vector: u64| -> Result<usize, i32> {
        let start = host_args.len();
        while vector != 0 {
            let mut pointer = [0; 8];
            copy(vector, &mut pointer, false)?;
            let pointer = u64::from_ne_bytes(pointer);
            if pointer == 0 {
                break;
            }

            host_args.push(pointer);
            if host_args.len() > 262144 / 8 {
                return Err(libc::E2BIG);
            }

            vector = vector.wrapping_add(8);
        }

        Ok(host_args.len() - start)
    };

    let argc = append(argv)?;
    append(envp)?;
    let count = std::ffi::CString::new(argc.to_string()).map_err(|_| libc::EINVAL)?;
    host_args.insert(2, count.as_ptr() as u64);
    host_args.push(0);

    unsafe {
        linux::syscall(
            libc::SYS_faccessat2,
            [
                libc::AT_FDCWD as u64,
                name.as_ptr() as u64,
                libc::X_OK as u64,
                libc::AT_EACCESS as u64,
                0,
                0,
            ],
        )?;
    }

    let path = std::ffi::OsStr::from_bytes(name.to_bytes());
    let data = std::fs::read(path)
        .map_err(|error| errno::translate(error.raw_os_error().unwrap_or(libc::EIO)))?;
    crate::elf::Elf::parse(&data).map_err(|_| libc::ENOEXEC)?;

    unsafe {
        linux::syscall(
            libc::SYS_execve,
            [
                c"/proc/self/exe".as_ptr() as u64,
                host_args.as_ptr() as u64,
                0,
                0,
                0,
                0,
            ],
        )
    }
}
