use core::arch::asm;

use crate::syscall::{SyscallResult, errno};

pub unsafe fn syscall(number: i64, args: [u64; 6]) -> SyscallResult {
    let ret: u64;

    unsafe {
        asm!(
            "syscall",
            inlateout("rax") number => ret,
            in("rdi") args[0],
            in("rsi") args[1],
            in("rdx") args[2],
            in("r10") args[3],
            in("r8") args[4],
            in("r9") args[5],
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }

    errno::from_linux(ret)
}
