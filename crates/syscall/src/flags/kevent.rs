use std::time::Duration;

use crate::errno;

pub const ADD: u16 = 1;
pub const DELETE: u16 = 2;
pub const ENABLE: u16 = 4;
pub const DISABLE: u16 = 8;
pub const ONESHOT: u16 = 16;
pub const CLEAR: u16 = 32;
pub const RECEIPT: u16 = 64;
pub const DISPATCH: u16 = 128;

pub const READ: i16 = -1;
pub const WRITE: i16 = -2;
pub const TIMER: i16 = -7;
pub const USER: i16 = -11;

pub const ERROR: u16 = 0x4000;
pub const EOF: u16 = 0x8000;
pub const NOTE_TRIGGER: u32 = 0x01000000;

pub fn timer_interval(fflags: u32, data: i64) -> Result<Duration, i32> {
    if data < 0 {
        return Err(errno::EINVAL);
    }

    let unit = match fflags {
        0 => 1_000_000,
        1 => 1_000_000_000,
        2 => 1000,
        4 => 1,
        _ => return Err(errno::EINVAL),
    };

    Ok(Duration::from_nanos(
        (data as u64).checked_mul(unit).ok_or(errno::EINVAL)?.max(1),
    ))
}

pub fn user_flags(old: u32, fflags: u32) -> u32 {
    let old = old & 0xffffff;
    let value = fflags & 0xffffff;

    match fflags >> 30 {
        1 => old & value,
        2 => old | value,
        3 => value,
        _ => old,
    }
}
