use nix::libc;

// FreeBSD POLLWRBAND occupies the Linux POLLWRNORM bit.
const WRBAND: i16 = 0x100;

pub fn to_linux(events: i16) -> i16 {
    translate(events, WRBAND, libc::POLLWRBAND)
}

pub fn to_freebsd(events: i16) -> i16 {
    translate(events, libc::POLLWRBAND, WRBAND)
}

fn translate(events: i16, source: i16, target: i16) -> i16 {
    let mut result = events & 0xff;

    if events & source != 0 {
        result |= target;
    }

    result
}
