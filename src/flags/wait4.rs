use nix::libc;

use crate::syscall::errno;

// FreeBSD sys/sys/wait.h
const WNOHANG: u32 = 1;
const WUNTRACED: u32 = 2;
const WCONTINUED: u32 = 4;
const WNOWAIT: u32 = 8;

pub fn to_linux(mut options: u32) -> Result<i32, i32> {
    // Linux waitid requires an explicit event mask.
    let mut translated = libc::WEXITED;

    for (bsd, linux) in [
        (WNOHANG, libc::WNOHANG),
        (WUNTRACED, libc::WSTOPPED),
        (WCONTINUED, libc::WCONTINUED),
        (WNOWAIT, libc::WNOWAIT),
    ] {
        if options & bsd != 0 {
            translated |= linux;
            options &= !bsd;
        }
    }

    if options != 0 {
        return Err(errno::EINVAL);
    }

    Ok(translated)
}
