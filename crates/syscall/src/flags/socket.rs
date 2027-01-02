use crate::errno;
use nix::libc as l;

pub fn family_to_linux(value: u32) -> Result<u32, i32> {
    match value {
        0..=2 => Ok(value),
        28 => Ok(10),
        _ => Err(47),
    }
}

pub fn family_from_linux(value: u8) -> u8 {
    if value == l::AF_INET6 as u8 {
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
        translated |= l::SOCK_CLOEXEC as u32;
    }

    if kind & NONBLOCK != 0 {
        translated |= l::SOCK_NONBLOCK as u32;
    }

    Ok(translated as u64)
}

// FreeBSD sys/sys/socket.h
const MESSAGE_FLAGS: &[(u32, i32)] = &[
    (0x01, l::MSG_OOB),
    (0x02, l::MSG_PEEK),
    (0x04, l::MSG_DONTROUTE),
    (0x08, l::MSG_EOR),
    (0x10, l::MSG_TRUNC),
    (0x20, l::MSG_CTRUNC),
    (0x40, l::MSG_WAITALL),
    (0x80, l::MSG_DONTWAIT),
    (0x20000, l::MSG_NOSIGNAL),
    (0x40000, l::MSG_CMSG_CLOEXEC),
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
            1 => l::SO_DEBUG,
            2 => l::SO_ACCEPTCONN,
            4 => l::SO_REUSEADDR,
            8 => l::SO_KEEPALIVE,
            16 => l::SO_DONTROUTE,
            32 => l::SO_BROADCAST,
            128 => l::SO_LINGER,
            256 => l::SO_OOBINLINE,
            512 | 65536 => l::SO_REUSEPORT,
            4097 => l::SO_SNDBUF,
            4098 => l::SO_RCVBUF,
            4099 => l::SO_SNDLOWAT,
            4100 => l::SO_RCVLOWAT,
            4101 => l::SO_SNDTIMEO,
            4102 => l::SO_RCVTIMEO,
            4103 => l::SO_ERROR,
            4104 => l::SO_TYPE,
            4106 => l::SO_PROTOCOL,
            _ => return Err(42),
        },
        6 => match name {
            1 => l::TCP_NODELAY,
            2 => l::TCP_MAXSEG,
            4 => l::TCP_CORK,
            5 => l::TCP_QUICKACK,
            16 => l::TCP_INFO,
            256 => l::TCP_KEEPIDLE,
            512 => l::TCP_KEEPINTVL,
            1024 => l::TCP_KEEPCNT,
            _ => return Err(42),
        },
        0 => match name {
            1 => l::IP_OPTIONS,
            3 => l::IP_TOS,
            4 => l::IP_TTL,
            9 => l::IP_MULTICAST_IF,
            10 => l::IP_MULTICAST_TTL,
            11 => l::IP_MULTICAST_LOOP,
            12 => l::IP_ADD_MEMBERSHIP,
            13 => l::IP_DROP_MEMBERSHIP,
            _ => return Err(42),
        },
        41 => match name {
            4 => l::IPV6_UNICAST_HOPS,
            9 => l::IPV6_MULTICAST_IF,
            10 => l::IPV6_MULTICAST_HOPS,
            11 => l::IPV6_MULTICAST_LOOP,
            12 => l::IPV6_ADD_MEMBERSHIP,
            13 => l::IPV6_DROP_MEMBERSHIP,
            27 => l::IPV6_V6ONLY,
            49 => l::IPV6_RECVPKTINFO,
            57 => l::IPV6_RECVTCLASS,
            61 => l::IPV6_TCLASS,
            _ => return Err(42),
        },
        _ => return Err(42),
    };
    let level = if level == 65535 { l::SOL_SOCKET } else { level };
    Ok((level as u64, option as u64))
}
