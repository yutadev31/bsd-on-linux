use std::mem;

use nix::libc;

use crate::{SyscallResult, errno, guest::copy, linux};

pub fn ioctl(mut args: [u64; 6]) -> SyscallResult {
    // FreeBSD _IO, _IOR and _IOW encode direction and payload size.
    let request = match args[1] {
        0x2000_6601 => libc::FIOCLEX,
        0x2000_6602 => libc::FIONCLEX,
        0x4004_667f => libc::FIONREAD,
        0x8004_667e => libc::FIONBIO,
        0x4004_6677 => libc::TIOCOUTQ, // FIONWRITE
        0x802c_7414 => return set_termios(args[0], args[2], libc::TCSANOW),
        0x802c_7415 => return set_termios(args[0], args[2], libc::TCSADRAIN),
        0x802c_7416 => return set_termios(args[0], args[2], libc::TCSAFLUSH),
        0x402c_7413 => return get_termios(args[0], args[2]), // TIOCGETA
        0x2000_740d => libc::TIOCEXCL,
        0x2000_740e => libc::TIOCNXCL,
        0x2000_7461 => {
            args[2] = 0;
            libc::TIOCSCTTY
        }
        0x4004_7463 => libc::TIOCGSID,
        0x8008_7467 => libc::TIOCSWINSZ,
        0x4008_7468 => libc::TIOCGWINSZ,
        0x4004_7473 => libc::TIOCOUTQ,
        0x8004_7476 => libc::TIOCSPGRP,
        0x4004_7477 => libc::TIOCGPGRP,
        _ => {
            unsafe {
                linux::syscall(libc::SYS_fcntl, [args[0], libc::F_GETFD as u64, 0, 0, 0, 0])?
            };
            return Err(libc::ENOTTY);
        }
    };

    args[1] = request;
    unsafe { linux::syscall(libc::SYS_ioctl, args) }
}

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
const CONTROL_CHARS: [(usize, usize); 16] = [
    (libc::VEOF, 0),
    (libc::VEOL, 1),
    (libc::VEOL2, 2),
    (libc::VERASE, 3),
    (libc::VWERASE, 4),
    (libc::VKILL, 5),
    (libc::VREPRINT, 6),
    (libc::VINTR, 8),
    (libc::VQUIT, 9),
    (libc::VSUSP, 10),
    (libc::VSTART, 12),
    (libc::VSTOP, 13),
    (libc::VLNEXT, 14),
    (libc::VDISCARD, 15),
    (libc::VMIN, 16),
    (libc::VTIME, 17),
];

fn speed(rate: u32) -> u32 {
    match rate {
        0..=15 => [
            0, 50, 75, 110, 134, 150, 200, 300, 600, 1200, 1800, 2400, 4800, 9600, 19200, 38400,
        ][rate as usize],
        4097..=4111 => [
            57600, 115200, 230400, 460800, 500000, 576000, 921600, 1000000, 1152000, 1500000,
            2000000, 2500000, 3000000, 3500000, 4000000,
        ][rate as usize - 4097],
        _ => 0,
    }
}

fn get_termios(fd: u64, address: u64) -> SyscallResult {
    let mut settings = mem::MaybeUninit::<libc::termios>::uninit();

    if unsafe { libc::tcgetattr(fd as i32, settings.as_mut_ptr()) } == -1 {
        return Err(errno::translate(nix::errno::Errno::last_raw()));
    }

    let settings = unsafe { settings.assume_init() };

    // FreeBSD amd64 stores four flag words, 20 control characters and two speeds.
    let mut output = [0u8; 44];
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

    for (offset, value) in [
        (0, input),
        (
            4,
            (settings.c_oflag & libc::OPOST) | ((settings.c_oflag & libc::ONLCR) >> 1),
        ),
        (8, control),
        (12, local),
        (36, speed(unsafe { libc::cfgetispeed(&settings) })),
        (40, speed(unsafe { libc::cfgetospeed(&settings) })),
    ] {
        output[offset..offset + 4].copy_from_slice(&value.to_ne_bytes());
    }

    output[16..36].fill(0xff);
    for (source, target) in CONTROL_CHARS {
        let value = settings.c_cc[source];
        if value != 0 || target >= 16 {
            output[16 + target] = value;
        }
    }

    copy(address, &mut output, true)
}

fn set_termios(fd: u64, address: u64, action: i32) -> SyscallResult {
    let mut input = [0u8; 44];
    copy(address, &mut input, false)?;

    let word = |offset: usize| {
        let mut bytes = [0; 4];
        bytes.copy_from_slice(&input[offset..offset + 4]);
        u32::from_ne_bytes(bytes)
    };

    let mut settings = mem::MaybeUninit::<libc::termios>::uninit();
    if unsafe { libc::tcgetattr(fd as i32, settings.as_mut_ptr()) } == -1 {
        return Err(errno::translate(nix::errno::Errno::last_raw()));
    }

    let mut settings = unsafe { settings.assume_init() };
    let flags = word(0);
    settings.c_iflag = (flags & 0x1ff)
        | ((flags << 1) & (libc::IXON | libc::IMAXBEL | libc::IUTF8))
        | ((flags << 2) & libc::IXOFF)
        | ((flags >> 1) & libc::IXANY);
    settings.c_oflag = (word(4) & libc::OPOST) | ((word(4) << 1) & libc::ONLCR);
    settings.c_cflag = (settings.c_cflag & !(0xff0 | libc::CRTSCTS)) | ((word(8) >> 4) & 0xff0);
    if word(8) & 0x30000 != 0 {
        settings.c_cflag |= libc::CRTSCTS;
    }

    for (flag, bit) in LOCAL_FLAGS {
        settings.c_lflag &= !flag;
        if word(12) & (1 << bit) != 0 {
            settings.c_lflag |= flag;
        }
    }

    for (target, source) in CONTROL_CHARS {
        let value = input[16 + source];
        settings.c_cc[target] = if value == 0xff && source < 16 {
            0
        } else {
            value
        };
    }

    let rate = |baud| {
        (0..=15)
            .chain(4097..=4111)
            .find(|&rate| speed(rate) == baud)
            .ok_or(errno::EINVAL)
    };
    let output = rate(word(40))?;
    let input = rate(word(36))?;
    if unsafe { libc::cfsetospeed(&mut settings, output) } == -1
        || unsafe { libc::cfsetispeed(&mut settings, input) } == -1
        || unsafe { libc::tcsetattr(fd as i32, action, &settings) } == -1
    {
        return Err(errno::translate(nix::errno::Errno::last_raw()));
    }

    Ok(crate::SyscallReturn { rax: 0, rdx: None })
}
