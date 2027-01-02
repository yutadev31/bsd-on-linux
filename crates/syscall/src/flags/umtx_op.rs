use nix::libc;

use crate::errno;

pub fn wait_to_linux(flags: u32, clock: u32) -> Result<i32, i32> {
    let mut command = libc::FUTEX_WAIT;

    if flags > 1 || !matches!(clock, 0 | 4) {
        return Err(errno::EINVAL);
    }

    if flags == 1 {
        command = libc::FUTEX_WAIT_BITSET;
        if clock == 0 {
            command |= libc::FUTEX_CLOCK_REALTIME;
        }
    }

    Ok(command)
}
