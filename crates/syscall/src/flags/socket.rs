use crate::errno;
use nix::libc;

pub fn family_to_linux(value: u32) -> Result<u32, i32> {
    match value {
        0..=2 => Ok(value),
        28 => Ok(10),
        _ => Err(47),
    }
}

pub fn family_from_linux(value: u8) -> u8 {
    if value == libc::AF_INET6 as u8 {
        28
    } else {
        value
    }
}

pub fn type_to_linux(kind: u32) -> Result<u64, i32> {
    const CLOEXEC: u32 = 0x1000_0000;
    const NONBLOCK: u32 = 0x2000_0000;

    if kind & !(0xf | CLOEXEC | NONBLOCK) != 0 {
        return Err(errno::EINVAL);
    }

    let mut translated = kind & 0xf;

    if kind & CLOEXEC != 0 {
        translated |= libc::SOCK_CLOEXEC as u32;
    }

    if kind & NONBLOCK != 0 {
        translated |= libc::SOCK_NONBLOCK as u32;
    }

    Ok(translated as u64)
}

// FreeBSD sys/sys/socket.h
const MESSAGE_FLAGS: &[(u32, i32)] = &[
    (0x01, libc::MSG_OOB),
    (0x02, libc::MSG_PEEK),
    (0x04, libc::MSG_DONTROUTE),
    (0x08, libc::MSG_EOR),
    (0x10, libc::MSG_TRUNC),
    (0x20, libc::MSG_CTRUNC),
    (0x40, libc::MSG_WAITALL),
    (0x80, libc::MSG_DONTWAIT),
    (0x20000, libc::MSG_NOSIGNAL),
    (0x40000, libc::MSG_CMSG_CLOEXEC),
];

pub fn message_to_linux(mut flags: u32) -> Result<u64, i32> {
    let mut translated = 0;

    for &(bsd, linux) in MESSAGE_FLAGS {
        if flags & bsd != 0 {
            translated |= linux;
            flags &= !bsd;
        }
    }

    if flags != 0 {
        return Err(errno::EINVAL);
    }

    Ok(translated as u64)
}

pub fn message_from_linux(flags: u32) -> u32 {
    let mut translated = 0;

    for &(bsd, linux) in MESSAGE_FLAGS {
        if flags & linux as u32 != 0 {
            translated |= bsd;
        }
    }

    translated
}

pub fn option_to_linux(level: i32, name: i32) -> Result<(u64, u64), i32> {
    let option = match level {
        65535 => match name {
            1 => libc::SO_DEBUG,
            2 => libc::SO_ACCEPTCONN,
            4 => libc::SO_REUSEADDR,
            8 => libc::SO_KEEPALIVE,
            16 => libc::SO_DONTROUTE,
            32 => libc::SO_BROADCAST,
            128 => libc::SO_LINGER,
            256 => libc::SO_OOBINLINE,
            512 | 65536 => libc::SO_REUSEPORT,
            4097 => libc::SO_SNDBUF,
            4098 => libc::SO_RCVBUF,
            4099 => libc::SO_SNDLOWAT,
            4100 => libc::SO_RCVLOWAT,
            4101 => libc::SO_SNDTIMEO,
            4102 => libc::SO_RCVTIMEO,
            4103 => libc::SO_ERROR,
            4104 => libc::SO_TYPE,
            4106 => libc::SO_PROTOCOL,
            _ => return Err(42),
        },
        6 => match name {
            1 => libc::TCP_NODELAY,
            2 => libc::TCP_MAXSEG,
            4 => libc::TCP_CORK,
            5 => libc::TCP_QUICKACK,
            16 => libc::TCP_INFO,
            256 => libc::TCP_KEEPIDLE,
            512 => libc::TCP_KEEPINTVL,
            1024 => libc::TCP_KEEPCNT,
            _ => return Err(42),
        },
        0 => match name {
            1 => libc::IP_OPTIONS,
            3 => libc::IP_TOS,
            4 => libc::IP_TTL,
            9 => libc::IP_MULTICAST_IF,
            10 => libc::IP_MULTICAST_TTL,
            11 => libc::IP_MULTICAST_LOOP,
            12 => libc::IP_ADD_MEMBERSHIP,
            13 => libc::IP_DROP_MEMBERSHIP,
            _ => return Err(42),
        },
        41 => match name {
            4 => libc::IPV6_UNICAST_HOPS,
            9 => libc::IPV6_MULTICAST_IF,
            10 => libc::IPV6_MULTICAST_HOPS,
            11 => libc::IPV6_MULTICAST_LOOP,
            12 => libc::IPV6_ADD_MEMBERSHIP,
            13 => libc::IPV6_DROP_MEMBERSHIP,
            27 => libc::IPV6_V6ONLY,
            49 => libc::IPV6_RECVPKTINFO,
            57 => libc::IPV6_RECVTCLASS,
            61 => libc::IPV6_TCLASS,
            _ => return Err(42),
        },
        _ => return Err(42),
    };

    let level = if level == 65535 {
        libc::SOL_SOCKET
    } else {
        level
    };

    Ok((level as u64, option as u64))
}
