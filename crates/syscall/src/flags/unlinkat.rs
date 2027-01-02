use nix::libc;

use crate::errno;

pub fn to_linux(flags: u32) -> Result<i32, i32> {
    const AT_REMOVEDIR: u32 = 0x800;

    match flags {
        0 => Ok(0),
        AT_REMOVEDIR => Ok(libc::AT_REMOVEDIR),
        _ => Err(errno::EINVAL),
    }
}
