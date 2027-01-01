use nix::libc::{SYS_exit_group, SYS_fork};

use crate::syscall::{SyscallResult, handler, linux};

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
