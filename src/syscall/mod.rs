mod dispatch;
pub(crate) mod errno;
mod guest;
pub mod handler;
mod handlers;
mod linux;
mod numbers;

pub struct Syscall {
    pub number: u64,
    pub args: [u64; 6],
}

pub struct SyscallReturn {
    pub rax: u64,
    pub rdx: Option<u64>,
}

pub type SyscallResult = Result<SyscallReturn, i32>;
