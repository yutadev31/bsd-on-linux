use nix::libc;

use crate::errno;

const FLAGS: [(u32, i32); 7] = [
    (1, libc::SA_ONSTACK),
    (2, libc::SA_RESTART),
    (4, libc::SA_RESETHAND),
    (8, libc::SA_NOCLDSTOP),
    (16, libc::SA_NODEFER),
    (32, libc::SA_NOCLDWAIT),
    (64, libc::SA_SIGINFO),
];

pub fn to_linux(flags: u32) -> Result<u64, i32> {
    if flags & !127 != 0 {
        return Err(errno::EINVAL);
    }

    const SA_RESTORER: u64 = 0x04000000;
    let mut result = SA_RESTORER;

    for (guest, linux) in FLAGS {
        if flags & guest != 0 {
            result |= linux as u32 as u64;
        }
    }

    Ok(result)
}

pub fn to_freebsd(flags: u64) -> u32 {
    let mut result = 0;

    for (guest, linux) in FLAGS {
        if flags as i32 & linux != 0 {
            result |= guest;
        }
    }

    result
}
