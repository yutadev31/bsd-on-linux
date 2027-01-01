use nix::libc;

use crate::syscall::errno;

const AT_FDCWD: i32 = -100;
const AT_SYMLINK_NOFOLLOW: u32 = 0x200;

pub fn dirfd_to_linux(fd: i32) -> i32 {
    match fd {
        AT_FDCWD => libc::AT_FDCWD,
        _ => fd,
    }
}

pub fn to_linux(mut flags: u32) -> Result<i32, i32> {
    let mut translated = 0;

    if flags & AT_SYMLINK_NOFOLLOW != 0 {
        translated |= libc::AT_SYMLINK_NOFOLLOW;
        flags &= !AT_SYMLINK_NOFOLLOW;
    }

    if flags != 0 {
        return Err(errno::EINVAL);
    }

    Ok(translated)
}
