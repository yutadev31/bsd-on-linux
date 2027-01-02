use crate::errno;

use super::open;

pub fn to_linux(flags: u32) -> Result<i32, i32> {
    if flags & !(0x0000_0004 | 0x0010_0000) != 0 {
        return Err(errno::EINVAL);
    }

    open::to_linux(flags)
}
