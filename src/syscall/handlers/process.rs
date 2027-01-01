use nix::libc::SYS_exit_group;

use crate::syscall::linux;

pub fn exit(args: [u64; 6]) -> ! {
    let _ = unsafe { linux::syscall(SYS_exit_group, args) };
    unreachable!()
}
