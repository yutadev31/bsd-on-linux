use nix::libc;

use crate::syscall::errno;

pub const AT_SYMLINK_FOLLOW: u32 = 0x0400;
const AT_RESOLVE_BENEATH: u32 = 0x2000;
const AT_EMPTY_PATH: u32 = 0x4000;

pub fn to_linux(flags: u32) -> Result<i32, i32> {
    if flags & !(AT_SYMLINK_FOLLOW | AT_RESOLVE_BENEATH | AT_EMPTY_PATH) != 0 {
        return Err(errno::EINVAL);
    }

    // Linux linkat cannot constrain source lookup to the directory fd.
    if flags & AT_RESOLVE_BENEATH != 0 {
        return Err(errno::EOPNOTSUPP);
    }

    let mut translated = 0;

    if flags & AT_SYMLINK_FOLLOW != 0 {
        translated |= libc::AT_SYMLINK_FOLLOW;
    }

    if flags & AT_EMPTY_PATH != 0 {
        translated |= libc::AT_EMPTY_PATH;
    }

    Ok(translated)
}
