use core::arch::asm;

use nix::libc::SYS_write;

use crate::syscall::{SyscallResult, errno};

pub fn write(args: [u64; 6]) -> SyscallResult {
    let fd = args[0];
    let buf = args[1];
    let count = args[2];

    let ret: u64;

    unsafe {
        asm!(
            "syscall",
            inlateout("rax") SYS_write => ret,
            in("rdi") fd as usize,
            in("rsi") buf,
            in("rdx") count,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }

    errno::from_linux(ret)
}
