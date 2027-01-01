use crate::syscall::{
    Syscall, SyscallResult,
    errno::ENOSYS,
    handlers,
    numbers::{SYS_CLOSE, SYS_EXIT, SYS_FORK, SYS_OPEN, SYS_READ, SYS_WRITE},
};

pub fn dispatch(syscall: Syscall) -> SyscallResult {
    match syscall.number {
        SYS_EXIT => handlers::process::exit(syscall.args),
        SYS_FORK => handlers::process::fork(),
        SYS_READ => handlers::fs::read(syscall.args),
        SYS_WRITE => handlers::fs::write(syscall.args),
        SYS_OPEN => handlers::fs::open(syscall.args),
        SYS_CLOSE => handlers::fs::close(syscall.args),
        _ => Err(ENOSYS),
    }
}
