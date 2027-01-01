use std::arch::asm;

use nix::libc::SYS_exit_group;

pub fn exit(args: [u64; 6]) -> ! {
    let status = args[0];

    unsafe {
        asm!(
            "syscall",
            in("rax") SYS_exit_group,
            in("rdi") status as u64,
            options(noreturn, nostack),
        );
    }
}
