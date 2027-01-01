use crate::syscall::{
    Syscall, SyscallResult,
    errno::ENOSYS,
    handlers,
    numbers::{
        SYS___GETCWD, SYS___SYSCTL, SYS_CHDIR, SYS_CLOSE, SYS_COPY_FILE_RANGE, SYS_EXIT,
        SYS_FCHDIR, SYS_FORK, SYS_FSTAT, SYS_FSTATAT, SYS_GETDIRENTRIES, SYS_GETEGID, SYS_GETEUID,
        SYS_GETGID, SYS_GETRANDOM, SYS_GETRLIMIT, SYS_GETUID, SYS_ISSETUGID, SYS_LINK, SYS_LINKAT,
        SYS_MINHERIT, SYS_MMAP, SYS_MPROTECT, SYS_MUNMAP, SYS_OPEN, SYS_OPENAT, SYS_READ,
        SYS_RENAME, SYS_SYMLINK, SYS_SYMLINKAT, SYS_THR_SELF, SYS_UNLINK, SYS_WRITE, SYS_WRITEV,
    },
};

pub fn dispatch(syscall: Syscall) -> SyscallResult {
    // Keep the match arms in ascending order by FreeBSD syscall number.
    // Implement syscall translation in syscall/handlers/.
    match syscall.number {
        SYS_EXIT => handlers::process::exit(syscall.args),
        SYS_FORK => handlers::process::fork(),
        SYS_READ => handlers::fs::read(syscall.args),
        SYS_WRITE => handlers::fs::write(syscall.args),
        SYS_OPEN => handlers::fs::open(syscall.args),
        SYS_CLOSE => handlers::fs::close(syscall.args),
        SYS_LINK => handlers::fs::link(syscall.args),
        SYS_UNLINK => handlers::fs::unlink(syscall.args),
        SYS_CHDIR => handlers::fs::chdir(syscall.args),
        SYS_FCHDIR => handlers::fs::fchdir(syscall.args),
        SYS_GETUID => handlers::process::getuid(syscall.args),
        SYS_GETEUID => handlers::process::geteuid(syscall.args),
        SYS_GETEGID => handlers::process::getegid(syscall.args),
        SYS_SYMLINK => handlers::fs::symlink(syscall.args),
        SYS_GETGID => handlers::process::getgid(syscall.args),
        SYS_MUNMAP => handlers::memory::munmap(syscall.args),
        SYS_MPROTECT => handlers::memory::mprotect(syscall.args),
        SYS_WRITEV => handlers::fs::writev(syscall.args),
        SYS_RENAME => handlers::fs::rename(syscall.args),
        SYS_GETRLIMIT => handlers::process::getrlimit(syscall.args),
        SYS___SYSCTL => handlers::process::sysctl(syscall.args),
        SYS_MINHERIT => handlers::memory::minherit(syscall.args),
        SYS_ISSETUGID => handlers::process::issetugid(),
        SYS___GETCWD => handlers::fs::getcwd(syscall.args),
        SYS_THR_SELF => handlers::process::thr_self(syscall.args),
        SYS_MMAP => handlers::memory::mmap(syscall.args),
        SYS_LINKAT => handlers::fs::linkat(syscall.args),
        SYS_OPENAT => handlers::fs::openat(syscall.args),
        SYS_SYMLINKAT => handlers::fs::symlinkat(syscall.args),
        SYS_FSTAT => handlers::fs::fstat(syscall.args),
        SYS_FSTATAT => handlers::fs::fstatat(syscall.args),
        SYS_GETDIRENTRIES => handlers::fs::getdirentries(syscall.args),
        SYS_GETRANDOM => handlers::process::getrandom(syscall.args),
        SYS_COPY_FILE_RANGE => handlers::fs::copy_file_range(syscall.args),
        _ => Err(ENOSYS),
    }
}
