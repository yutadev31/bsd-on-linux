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

    if is_child && handler::enable_dispatch().is_err() {
        exit([1, 0, 0, 0, 0, 0]);
    }

    result.rdx = Some(u64::from(is_child));
    Ok(result)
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

    let [path, mut argv, envp, ..] = args;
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
    loop {
        let mut pointer = [0; 8];
        copy(argv, &mut pointer, false)?;
        let pointer = u64::from_ne_bytes(pointer);
        host_args.push(pointer);
        if pointer == 0 {
            break;
        }
        if host_args.len() > 262144 / 8 {
            return Err(libc::E2BIG);
        }
        argv = argv.wrapping_add(8);
    }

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
                envp,
                0,
                0,
                0,
            ],
        )
    }
}
