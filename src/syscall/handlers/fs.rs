use nix::libc::{SYS_read, SYS_write};

use crate::syscall::{SyscallResult, linux};

pub fn read(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_read, args) }
}

pub fn write(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_write, args) }
}
