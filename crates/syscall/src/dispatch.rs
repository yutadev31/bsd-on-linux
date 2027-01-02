use crate::{Syscall, SyscallResult, errno::ENOSYS, handlers, numbers::*};

pub enum DispatchOutcome {
    Return(SyscallResult),
    RestoreContext,
    ResumeHost {
        entry: unsafe extern "C" fn(),
        stack: usize,
    },
}

pub fn dispatch(syscall: Syscall, context: &mut nix::libc::ucontext_t) -> DispatchOutcome {
    let mask = &mut context.uc_sigmask;

    // Keep the match arms in ascending order by FreeBSD syscall number.
    // Implement syscall translation in syscall/handlers/.
    let result = match syscall.number {
        SYS_EXIT => handlers::process::exit(syscall.args),
        SYS_FORK => handlers::process::fork(),
        SYS_READ => handlers::fs::io::read(syscall.args),
        SYS_WRITE => handlers::fs::io::write(syscall.args),
        SYS_OPEN => handlers::fs::fd::open(syscall.args),
        SYS_CLOSE => handlers::fs::fd::close(syscall.args),
        SYS_WAIT4 => handlers::process::wait4(syscall.args),
        SYS_LINK => handlers::fs::path::link(syscall.args),
        SYS_READLINK => handlers::fs::path::readlink(syscall.args),
        SYS_MKDIR => handlers::fs::path::mkdir(syscall.args),
        SYS_RMDIR => handlers::fs::path::rmdir(syscall.args),
        SYS_RENAMEAT => handlers::fs::path::renameat(syscall.args),
        SYS_UNLINKAT => handlers::fs::path::unlinkat(syscall.args),
        SYS_PATHCONF => handlers::fs::path::pathconf(syscall.args),
        SYS_LPATHCONF => handlers::fs::path::lpathconf(syscall.args),
        SYS_UNLINK => handlers::fs::path::unlink(syscall.args),
        SYS_CHDIR => handlers::fs::dir::chdir(syscall.args),
        SYS_FCHDIR => handlers::fs::dir::fchdir(syscall.args),
        SYS_CHMOD => handlers::fs::stat::chmod(syscall.args),
        SYS_CHOWN => handlers::fs::stat::chown(syscall.args),
        SYS_GETPID => handlers::process::getpid(syscall.args),
        SYS_GETUID => handlers::process::getuid(syscall.args),
        SYS_GETEUID => handlers::process::geteuid(syscall.args),
        SYS_GETEGID => handlers::process::getegid(syscall.args),
        SYS_RECVMSG => handlers::socket::recvmsg(syscall.args),
        SYS_SENDMSG => handlers::socket::sendmsg(syscall.args),
        SYS_RECVFROM => handlers::socket::recvfrom(syscall.args),
        SYS_ACCEPT => handlers::socket::accept(syscall.args),
        SYS_GETPEERNAME => handlers::socket::getpeername(syscall.args),
        SYS_GETSOCKNAME => handlers::socket::getsockname(syscall.args),
        SYS_ACCESS => handlers::fs::path::access(syscall.args),
        SYS_KILL => {
            // A self-directed signal can arrive before kill returns.
            context.uc_mcontext.gregs[nix::libc::REG_RAX as usize] = 0;
            context.uc_mcontext.gregs[nix::libc::REG_EFL as usize] &= !1;
            handlers::signal::kill(syscall.args)
        }
        SYS_GETPPID => handlers::process::getppid(syscall.args),
        SYS_DUP => handlers::fs::fd::dup(syscall.args),
        SYS_SYMLINK => handlers::fs::path::symlink(syscall.args),
        SYS_GETGID => handlers::process::getgid(syscall.args),
        SYS_SIGALTSTACK => handlers::signal::sigaltstack(syscall.args, &mut context.uc_stack),
        SYS_IOCTL => handlers::fs::ioctl::ioctl(syscall.args),
        SYS_EXECVE => handlers::process::execve(syscall.args),
        SYS_MUNMAP => handlers::memory::munmap(syscall.args),
        SYS_MPROTECT => handlers::memory::mprotect(syscall.args),
        SYS_FCNTL => handlers::fs::fd::fcntl(syscall.args),
        SYS_SELECT => handlers::readiness::select(syscall.args, mask),
        SYS_DUP2 => handlers::fs::fd::dup2(syscall.args),
        SYS_GETTIMEOFDAY => handlers::time::gettimeofday(syscall.args),
        SYS_SOCKET => handlers::socket::socket(syscall.args),
        SYS_CONNECT => handlers::socket::connect(syscall.args),
        SYS_BIND => handlers::socket::bind(syscall.args),
        SYS_SETSOCKOPT => handlers::socket::setsockopt(syscall.args),
        SYS_LISTEN => handlers::socket::listen(syscall.args),
        SYS_GETSOCKOPT => handlers::socket::getsockopt(syscall.args),
        SYS_READV => handlers::fs::io::readv(syscall.args),
        SYS_WRITEV => handlers::fs::io::writev(syscall.args),
        SYS_FCHOWN => handlers::fs::stat::fchown(syscall.args),
        SYS_FCHMOD => handlers::fs::stat::fchmod(syscall.args),
        SYS_RENAME => handlers::fs::path::rename(syscall.args),
        SYS_SENDTO => handlers::socket::sendto(syscall.args),
        SYS_SHUTDOWN => handlers::socket::shutdown(syscall.args),
        SYS_SOCKETPAIR => handlers::socket::socketpair(syscall.args),
        SYS_GETRLIMIT => handlers::process::getrlimit(syscall.args),
        SYS___SYSCTL => handlers::process::sysctl(syscall.args),
        SYS_POLL => handlers::readiness::poll(syscall.args, mask),
        SYS_CLOCK_GETTIME => handlers::time::clock_gettime(syscall.args),
        SYS_NANOSLEEP => handlers::time::nanosleep(syscall.args),
        SYS_MINHERIT => handlers::memory::minherit(syscall.args),
        SYS_ISSETUGID => handlers::process::issetugid(),
        SYS_LCHOWN => handlers::fs::stat::lchown(syscall.args),
        SYS_LCHMOD => handlers::fs::stat::lchmod(syscall.args),
        SYS___GETCWD => handlers::fs::dir::getcwd(syscall.args),
        SYS_SIGPROCMASK => handlers::signal::sigprocmask(syscall.args, mask),
        SYS_SIGSUSPEND => {
            // The saved context must report EINTR even on explicit sigreturn.
            context.uc_mcontext.gregs[nix::libc::REG_RAX as usize] = nix::libc::EINTR as i64;
            context.uc_mcontext.gregs[nix::libc::REG_EFL as usize] |= 1;
            handlers::signal::sigsuspend(syscall.args)
        }
        SYS_SIGPENDING => handlers::signal::sigpending(syscall.args),
        SYS_SIGTIMEDWAIT => handlers::signal::sigtimedwait(syscall.args),
        SYS_SIGACTION => handlers::signal::sigaction(syscall.args),
        SYS_KQUEUE => handlers::kqueue::kqueue(),
        SYS_FREEBSD11_KEVENT => handlers::kqueue::kevent(syscall.args, mask, 32),
        SYS_SIGRETURN => {
            return match handlers::signal::sigreturn(syscall.args[0], context) {
                Ok(()) => DispatchOutcome::RestoreContext,
                Err(error) => DispatchOutcome::Return(Err(error)),
            };
        }
        SYS_SIGWAIT => handlers::signal::sigwait(syscall.args),
        SYS_THR_EXIT => return handlers::thread::thr_exit(syscall.args[0]),
        SYS_THR_SELF => handlers::process::thr_self(syscall.args),
        SYS__UMTX_OP => handlers::thread::umtx_op(syscall.args),
        SYS_THR_NEW => handlers::thread::thr_new(syscall.args),
        SYS_PREADV => handlers::fs::io::preadv(syscall.args),
        SYS_PWRITEV => handlers::fs::io::pwritev(syscall.args),
        SYS_PREAD => handlers::fs::io::pread(syscall.args),
        SYS_PWRITE => handlers::fs::io::pwrite(syscall.args),
        SYS_MMAP => handlers::memory::mmap(syscall.args),
        SYS_LSEEK => handlers::fs::io::lseek(syscall.args),
        SYS_FSYNC => handlers::fs::io::fsync(syscall.args),
        SYS_FDATASYNC => handlers::fs::io::fdatasync(syscall.args),
        SYS_FTRUNCATE => handlers::fs::io::ftruncate(syscall.args),
        SYS_LINKAT => handlers::fs::path::linkat(syscall.args),
        SYS_OPENAT => handlers::fs::fd::openat(syscall.args),
        SYS_SYMLINKAT => handlers::fs::path::symlinkat(syscall.args),
        SYS_FCHMODAT => handlers::fs::stat::fchmodat(syscall.args),
        SYS_FCHOWNAT => handlers::fs::stat::fchownat(syscall.args),
        SYS_PSELECT => handlers::readiness::pselect(syscall.args, mask),
        SYS_PIPE2 => handlers::fs::fd::pipe2(syscall.args),
        SYS_PPOLL => handlers::readiness::ppoll(syscall.args, mask),
        SYS_FSTAT => handlers::fs::stat::fstat(syscall.args),
        SYS_FSTATAT => handlers::fs::stat::fstatat(syscall.args),
        SYS_GETDIRENTRIES => handlers::fs::dir::getdirentries(syscall.args),
        SYS_KEVENT => handlers::kqueue::kevent(syscall.args, mask, 64),
        SYS_GETRANDOM => handlers::process::getrandom(syscall.args),
        SYS_COPY_FILE_RANGE => handlers::fs::io::copy_file_range(syscall.args),
        _ => Err(ENOSYS),
    };

    DispatchOutcome::Return(result)
}
