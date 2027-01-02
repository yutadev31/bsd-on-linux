use nix::libc;

pub fn to_linux(mut flags: u32) -> Result<i32, i32> {
    const EINVAL: i32 = 22;
    const EOPNOTSUPP: i32 = 45;

    let mut translated = match flags & 3 {
        0 => libc::O_RDONLY,
        1 => libc::O_WRONLY,
        2 => libc::O_RDWR,
        _ => return Err(EINVAL),
    };

    // FreeBSD without a verification policy permits O_VERIFY opens.
    flags &= !(3 | 0x0020_0000);

    for &(bsd, linux) in FLAGS {
        if flags & bsd != 0 {
            translated |= linux;
            flags &= !bsd;
        }
    }

    if flags != 0
        || translated & libc::O_PATH != 0
            && translated & !(libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
                != 0
    {
        return Err(EOPNOTSUPP);
    }

    Ok(translated)
}

// FreeBSD sys/sys/fcntl.h
const FLAGS: &[(u32, i32)] = &[
    (0x0000_0004, libc::O_NONBLOCK),
    (0x0000_0008, libc::O_APPEND),
    (0x0000_0040, libc::O_ASYNC),
    (0x0000_0080, libc::O_SYNC),
    (0x0000_0100, libc::O_NOFOLLOW),
    (0x0000_0200, libc::O_CREAT),
    (0x0000_0400, libc::O_TRUNC),
    (0x0000_0800, libc::O_EXCL),
    (0x0000_8000, libc::O_NOCTTY),
    (0x0001_0000, libc::O_DIRECT),
    (0x0002_0000, libc::O_DIRECTORY),
    (0x0010_0000, libc::O_CLOEXEC),
    (0x0040_0000, libc::O_PATH),
    (0x0100_0000, libc::O_DSYNC),
];

pub fn status_to_freebsd(flags: i32) -> u32 {
    let mut result = (flags & libc::O_ACCMODE) as u32;

    for &(bsd, linux) in FLAGS {
        if flags & linux == linux {
            result |= bsd;
        }
    }

    result
}
