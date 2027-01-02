use std::sync::atomic::{AtomicU64, AtomicUsize};

mod flags;
pub use handler::{block_dispatch, init_syscall_dispatch};

static PAGE_SIZE: AtomicU64 = AtomicU64::new(0);
static STACK_TOP: AtomicUsize = AtomicUsize::new(0);
static STACK_SIZE: AtomicUsize = AtomicUsize::new(0);

mod dispatch;
pub(crate) mod errno;
mod guest;
mod handler;
mod handlers;
mod linux;
mod numbers;

struct Syscall {
    pub number: u64,
    pub args: [u64; 6],
}

struct SyscallReturn {
    pub rax: u64,
    pub rdx: Option<u64>,
}

type SyscallResult = Result<SyscallReturn, i32>;
