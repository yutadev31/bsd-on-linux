use nix::{
    libc,
    libc::{SYS_read, SYS_readv, SYS_write, SYS_writev},
};

use crate::{SyscallResult, errno, linux};

pub fn read(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_read, args) }
}

pub fn write(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_write, args) }
}

pub fn pread(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_pread64, args) }
}

pub fn pwrite(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_pwrite64, args) }
}

pub fn lseek(mut args: [u64; 6]) -> SyscallResult {
    args[2] = match args[2] as i32 {
        0 => libc::SEEK_SET,
        1 => libc::SEEK_CUR,
        2 => libc::SEEK_END,
        3 => libc::SEEK_HOLE,
        4 => libc::SEEK_DATA,
        _ => return Err(errno::EINVAL),
    } as u64;

    unsafe { linux::syscall(libc::SYS_lseek, args) }
}

pub fn fsync(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_fsync, args) }
}

pub fn fdatasync(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_fdatasync, args) }
}

pub fn ftruncate(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_ftruncate, args) }
}

pub fn readv(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_readv, args) }
}

pub fn writev(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_writev, args) }
}

pub fn preadv(args: [u64; 6]) -> SyscallResult {
    positioned_vectored_io(libc::SYS_preadv, args)
}

pub fn pwritev(args: [u64; 6]) -> SyscallResult {
    positioned_vectored_io(libc::SYS_pwritev, args)
}

fn positioned_vectored_io(number: i64, mut args: [u64; 6]) -> SyscallResult {
    // Linux treats -1 as a request to use the current file position.
    if (args[3] as i64) < 0 {
        return Err(errno::EINVAL);
    }

    // Linux splits the offset across two arguments.
    args[4] = args[3] >> 32;
    args[3] &= u32::MAX as u64;

    unsafe { linux::syscall(number, args) }
}

pub fn copy_file_range(args: [u64; 6]) -> SyscallResult {
    if args[5] as u32 != 0 {
        return Err(errno::EINVAL);
    }

    match unsafe { linux::syscall(libc::SYS_copy_file_range, args) } {
        // FreeBSD reports unsupported file types as EINVAL.
        Err(error) if error == libc::EXDEV || error == errno::EOPNOTSUPP => Err(errno::EINVAL),
        result => result,
    }
}
