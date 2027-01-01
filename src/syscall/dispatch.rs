use crate::syscall::{
    Syscall, SyscallResult,
    errno::ENOSYS,
    handlers,
    numbers::{SYS_EXIT, SYS_WRITE},
};

pub fn dispatch(syscall: Syscall) -> SyscallResult {
    match syscall.number {
        SYS_WRITE => handlers::fs::write(syscall.args),
        SYS_EXIT => handlers::process::exit(syscall.args),
        _ => Err(ENOSYS),
    }
}
