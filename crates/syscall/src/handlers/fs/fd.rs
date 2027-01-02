use std::mem;

use nix::{
    libc,
    libc::{SYS_close, SYS_open},
};

use crate::{SyscallResult, errno, flags, guest::copy, handlers, linux};

pub fn open(mut args: [u64; 6]) -> SyscallResult {
    args[1] = flags::open::to_linux(args[1] as u32)? as u64;

    let result = unsafe { linux::syscall(SYS_open, args) };
    translate_open_error(result, libc::AT_FDCWD as u64, args[0], args[1])
}

pub fn openat(mut args: [u64; 6]) -> SyscallResult {
    let [dirfd, _, options, ..] = &mut args;
    *dirfd = flags::fstatat::dirfd_to_linux(*dirfd as i32) as u64;
    *options = flags::open::to_linux(*options as u32)? as u64;

    let result = unsafe { linux::syscall(libc::SYS_openat, args) };
    translate_open_error(result, args[0], args[1], args[2])
}

fn translate_open_error(result: SyscallResult, dirfd: u64, path: u64, flags: u64) -> SyscallResult {
    if !matches!(result, Err(errno::ELOOP)) || flags as i32 & libc::O_NOFOLLOW == 0 {
        return result;
    }

    // Linux also returns ELOOP for cycles in intermediate path components.
    let mut stat = mem::MaybeUninit::<libc::stat>::uninit();
    let lookup = [
        dirfd,
        path,
        stat.as_mut_ptr() as u64,
        libc::AT_SYMLINK_NOFOLLOW as u64,
        0,
        0,
    ];
    unsafe { linux::syscall(libc::SYS_newfstatat, lookup)? };
    let mode = unsafe { stat.assume_init() }.st_mode;
    if mode & libc::S_IFMT == libc::S_IFLNK {
        return Err(errno::EMLINK);
    }

    result
}

pub fn close(args: [u64; 6]) -> SyscallResult {
    handlers::kqueue::close(args[0] as i32)?;
    unsafe { linux::syscall(SYS_close, args) }
}

pub fn dup(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_dup, args) }
}

pub fn dup2(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_dup2, args) }
}

pub fn fcntl(mut args: [u64; 6]) -> SyscallResult {
    let command = args[1] as i32;
    let value = args[2] as i32;

    args[1] = match command {
        0 => libc::F_DUPFD,
        1 => libc::F_GETFD,
        2 => {
            if value & 4 != 0 {
                return Err(errno::EOPNOTSUPP);
            }

            libc::F_SETFD
        }
        3 => libc::F_GETFL,
        4 => {
            // Only mutable status flags participate in F_SETFL.
            args[2] = flags::open::to_linux(value as u32 & 0x1004c)? as u64;
            libc::F_SETFL
        }
        5 => libc::F_GETOWN,
        6 => libc::F_SETOWN,
        10 => return dup2(args),
        7 | 11..=13 => return record_lock(args, command),
        17 => libc::F_DUPFD_CLOEXEC,
        18 => {
            if args[0] as i32 == value {
                args[1] = libc::F_SETFD as u64;
                args[2] = libc::FD_CLOEXEC as u64;
                let mut result = unsafe { linux::syscall(libc::SYS_fcntl, args) }?;
                result.rax = value as u64;
                return Ok(result);
            }

            args[2] = libc::O_CLOEXEC as u64;
            return unsafe { linux::syscall(libc::SYS_dup3, args) };
        }
        19 => libc::F_ADD_SEALS,
        20 => libc::F_GET_SEALS,
        8..=9 | 14..=16 | 21..=24 => return Err(errno::EOPNOTSUPP),
        _ => return Err(errno::EINVAL),
    } as u64;

    let mut result = unsafe { linux::syscall(libc::SYS_fcntl, args) }?;

    if command == 3 {
        result.rax = flags::open::status_to_freebsd(result.rax as i32) as u64;
    }

    Ok(result)
}

fn record_lock(mut args: [u64; 6], command: i32) -> SyscallResult {
    let address = args[2];
    let mut storage = [0; 32];
    let bytes = &mut storage[..if command == 7 { 24 } else { 32 }];
    copy(address, bytes, false)?;

    // FreeBSD amd64 puts the offsets before the lock type and whence.
    let mut lock: libc::flock = unsafe { mem::zeroed() };
    lock.l_start = i64::from_ne_bytes(bytes[..8].try_into().unwrap());
    lock.l_len = i64::from_ne_bytes(bytes[8..16].try_into().unwrap());
    lock.l_type = match i16::from_ne_bytes([bytes[20], bytes[21]]) {
        1 => libc::F_RDLCK,
        2 => libc::F_UNLCK,
        3 => libc::F_WRLCK,
        _ => return Err(errno::EINVAL),
    } as i16;
    lock.l_whence = i16::from_ne_bytes([bytes[22], bytes[23]]);

    args[1] = match command {
        7 | 11 => libc::F_GETLK,
        12 => libc::F_SETLK,
        _ => libc::F_SETLKW,
    } as u64;
    args[2] = &mut lock as *mut libc::flock as u64;

    let result = unsafe { linux::syscall(libc::SYS_fcntl, args) }?;

    if args[1] == libc::F_GETLK as u64 {
        let kind: i16 = match lock.l_type as i32 {
            libc::F_RDLCK => 1,
            libc::F_UNLCK => 2,
            libc::F_WRLCK => 3,
            _ => return Err(errno::EINVAL),
        };

        bytes[20..22].copy_from_slice(&kind.to_ne_bytes());

        if kind != 2 {
            bytes[..8].copy_from_slice(&lock.l_start.to_ne_bytes());
            bytes[8..16].copy_from_slice(&lock.l_len.to_ne_bytes());
            bytes[16..20].copy_from_slice(&lock.l_pid.to_ne_bytes());
            bytes[22..24].copy_from_slice(&lock.l_whence.to_ne_bytes());
            if command == 11 {
                bytes[24..28].fill(0);
            }
        }

        copy(address, bytes, true)?;
    }

    Ok(result)
}

pub fn pipe2(mut args: [u64; 6]) -> SyscallResult {
    let options = args[1] as u32;

    if options & !(0x0000_0004 | 0x0010_0000) != 0 {
        return Err(errno::EINVAL);
    }

    args[1] = flags::open::to_linux(options)? as u64;

    // Linux closes both descriptors if copying the pair to the guest fails.
    unsafe { linux::syscall(libc::SYS_pipe2, args) }
}
