use crate::errno;

use super::open;

pub fn validate_descriptor(flags: i32) -> Result<(), i32> {
    if flags & 4 != 0 {
        return Err(errno::EOPNOTSUPP);
    }

    Ok(())
}

pub fn status_to_linux(flags: u32) -> Result<i32, i32> {
    // Only mutable status flags participate in F_SETFL.
    open::to_linux(flags & 0x1004c)
}
