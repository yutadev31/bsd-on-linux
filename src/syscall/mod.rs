mod dispatch;
mod errno;
pub mod handler;
mod handlers;
mod linux;
mod numbers;

pub struct Syscall {
    pub number: u64,
    pub args: [u64; 6],
}

pub type SyscallResult = Result<u64, i32>;
