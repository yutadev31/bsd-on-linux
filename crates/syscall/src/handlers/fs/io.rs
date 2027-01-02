use nix::{
    libc,
    libc::{SYS_read, SYS_write, SYS_writev},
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

pub fn ftruncate(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_ftruncate, args) }
}
pub fn writev(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_writev, args) }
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
