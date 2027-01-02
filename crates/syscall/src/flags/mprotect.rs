use crate::errno;

pub fn validate(flags: u64) -> Result<(), i32> {
    if flags & !7 != 0 {
        return Err(errno::EINVAL);
    }

    Ok(())
}
