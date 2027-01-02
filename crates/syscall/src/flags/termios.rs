use nix::libc;

const LOCAL_FLAGS: [(u32, u32); 15] = [
    (libc::ECHOKE, 0),
    (libc::ECHOE, 1),
    (libc::ECHOK, 2),
    (libc::ECHO, 3),
    (libc::ECHONL, 4),
    (libc::ECHOPRT, 5),
    (libc::ECHOCTL, 6),
    (libc::ISIG, 7),
    (libc::ICANON, 8),
    (libc::IEXTEN, 10),
    (libc::EXTPROC, 11),
    (libc::TOSTOP, 22),
    (libc::FLUSHO, 23),
    (libc::PENDIN, 29),
    (libc::NOFLSH, 31),
];

pub fn to_freebsd(settings: &libc::termios) -> [u32; 4] {
    let mut input = settings.c_iflag & 0x1ff;
    input |= (settings.c_iflag & libc::IXON) >> 1;
    input |= (settings.c_iflag & libc::IXOFF) >> 2;
    input |= (settings.c_iflag & libc::IXANY) << 1;
    input |= (settings.c_iflag & libc::IMAXBEL) >> 1;
    input |= (settings.c_iflag & libc::IUTF8) >> 1;

    let mut control = (settings.c_cflag & 0xff0) << 4;
    control |= (settings.c_cflag & libc::CRTSCTS) >> 15;
    control |= (settings.c_cflag & libc::CRTSCTS) >> 14;

    let mut local = 0;

    for (flag, bit) in LOCAL_FLAGS {
        if settings.c_lflag & flag != 0 {
            local |= 1u32 << bit;
        }
    }

    let output = (settings.c_oflag & libc::OPOST) | ((settings.c_oflag & libc::ONLCR) >> 1);

    [input, output, control, local]
}

pub fn to_linux([flags, output, control, local]: [u32; 4], settings: &mut libc::termios) {
    settings.c_iflag = (flags & 0x1ff)
        | ((flags << 1) & (libc::IXON | libc::IMAXBEL | libc::IUTF8))
        | ((flags << 2) & libc::IXOFF)
        | ((flags >> 1) & libc::IXANY);
    settings.c_oflag = (output & libc::OPOST) | ((output << 1) & libc::ONLCR);
    settings.c_cflag = (settings.c_cflag & !(0xff0 | libc::CRTSCTS)) | ((control >> 4) & 0xff0);

    if control & 0x30000 != 0 {
        settings.c_cflag |= libc::CRTSCTS;
    }

    for (flag, bit) in LOCAL_FLAGS {
        settings.c_lflag &= !flag;

        if local & (1 << bit) != 0 {
            settings.c_lflag |= flag;
        }
    }
}
