use nix::libc::{SYS_close, SYS_open, SYS_read, SYS_write, SYS_writev};

use crate::{
    flags,
    syscall::{SyscallResult, linux},
};

pub fn read(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_read, args) }
}

pub fn write(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_write, args) }
}

pub fn open(mut args: [u64; 6]) -> SyscallResult {
    args[1] = flags::open::to_linux(args[1] as u32)? as u64;

    unsafe { linux::syscall(SYS_open, args) }
}

pub fn close(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_close, args) }
}

pub fn writev(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_writev, args) }
}
