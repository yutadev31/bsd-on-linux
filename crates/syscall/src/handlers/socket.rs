use crate::{SyscallResult, errno, guest::copy, linux};
use nix::libc as l;

type Args = [u64; 6];
type Address = [u8; 255];

fn family(value: u32) -> Result<u32, i32> {
    match value {
        0..=2 => Ok(value),
        28 => Ok(10),
        _ => Err(47),
    }
}

fn create(number: i64, mut a: Args) -> SyscallResult {
    a[0] = family(a[0] as u32)? as u64;
    let kind = a[1] as u32;
    if kind & !0x3000000f != 0 {
        return Err(errno::EINVAL);
    }
    a[1] = ((kind & 15)
        | ((kind >> 28 & 1) * l::SOCK_CLOEXEC as u32)
        | ((kind >> 29 & 1) * l::SOCK_NONBLOCK as u32)) as u64;
    unsafe { linux::syscall(number, a) }
}

pub fn socket(a: Args) -> SyscallResult {
    create(l::SYS_socket, a)
}
pub fn socketpair(a: Args) -> SyscallResult {
    create(l::SYS_socketpair, a)
}
pub fn listen(a: Args) -> SyscallResult {
    unsafe { linux::syscall(l::SYS_listen, a) }
}
pub fn shutdown(a: Args) -> SyscallResult {
    unsafe { linux::syscall(l::SYS_shutdown, a) }
}

fn input(buf: &mut Address, ptr: u64, len: u32) -> Result<u64, i32> {
    if !(2..=255).contains(&len) {
        return Err(errno::EINVAL);
    }
    copy(ptr, &mut buf[..len as usize], false)?;
    let domain = family(buf[1].into())?;
    buf[0] = domain as u8;
    buf[1] = 0;
    Ok(buf.as_mut_ptr() as u64)
}

fn output(buf: &mut Address, ptr: u64, capacity: u32, len: u32) -> Result<u32, i32> {
    let size = if buf[0] == 1 && len > 2 && buf[len as usize - 1] == 0 {
        len - 1
    } else {
        len
    };
    buf[1] = if buf[0] == 10 { 28 } else { buf[0] };
    buf[0] = size as u8;
    let count = size.min(capacity);
    if count > 0 {
        copy(ptr, &mut buf[..count as usize], true)?;
    }
    Ok(count)
}

fn flags(value: u32) -> Result<u64, i32> {
    if value & !0x600ff != 0 {
        return Err(errno::EINVAL);
    }
    Ok(((value & 7)
        | ((value & 8) << 4)
        | ((value & 16) << 1)
        | ((value & 32) >> 2)
        | ((value & 64) << 2)
        | ((value & 128) >> 1)
        | ((value & 0x20000) >> 3)
        | ((value & 0x40000) << 12)) as u64)
}

fn send(number: i64, mut a: Args, index: usize) -> SyscallResult {
    let mut buf = [0; 255];
    if a[index] != 0 {
        a[index] = input(&mut buf, a[index], a[index + 1] as u32)?;
    }
    unsafe { linux::syscall(number, a) }
}

pub fn bind(a: Args) -> SyscallResult {
    send(l::SYS_bind, a, 1)
}
pub fn connect(a: Args) -> SyscallResult {
    send(l::SYS_connect, a, 1)
}
pub fn sendto(mut a: Args) -> SyscallResult {
    a[3] = flags(a[3] as u32)?;
    send(l::SYS_sendto, a, 4)
}

fn receive(number: i64, mut a: Args, index: usize) -> SyscallResult {
    let (ptr, length) = (a[index], a[index + 1]);
    if ptr == 0 && matches!(number, l::SYS_accept | l::SYS_recvfrom) {
        a[index + 1] = 0;
        return unsafe { linux::syscall(number, a) };
    }

    let mut capacity = [0; 4];
    copy(length, &mut capacity, false)?;
    let mut buf = [0; 255];
    let mut len = 255u32;
    a[index] = buf.as_mut_ptr() as u64;
    a[index + 1] = &mut len as *mut u32 as u64;
    let result = unsafe { linux::syscall(number, a) }?;
    let write = (|| {
        let count = output(&mut buf, ptr, u32::from_ne_bytes(capacity), len)?;
        copy(length, &mut count.to_ne_bytes(), true)
    })();
    if write.is_err() && number == l::SYS_accept {
        unsafe {
            l::close(result.rax as i32);
        }
    }
    write?;
    Ok(result)
}

pub fn accept(a: Args) -> SyscallResult {
    receive(l::SYS_accept, a, 1)
}
pub fn getsockname(a: Args) -> SyscallResult {
    receive(l::SYS_getsockname, a, 1)
}
pub fn getpeername(a: Args) -> SyscallResult {
    receive(l::SYS_getpeername, a, 1)
}
pub fn recvfrom(mut a: Args) -> SyscallResult {
    a[3] = flags(a[3] as u32)?;
    receive(l::SYS_recvfrom, a, 4)
}

fn option(a: &mut Args) -> Result<(), i32> {
    let name = a[2] as i32;
    a[2] = match a[1] as i32 {
        65535 => {
            a[1] = l::SOL_SOCKET as u64;
            match name {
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
            }
        }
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
    } as u64;
    Ok(())
}

pub fn setsockopt(mut a: Args) -> SyscallResult {
    option(&mut a)?;
    unsafe { linux::syscall(l::SYS_setsockopt, a) }
}

pub fn getsockopt(mut a: Args) -> SyscallResult {
    option(&mut a)?;
    let result = unsafe { linux::syscall(l::SYS_getsockopt, a) }?;
    if a[1] == 1 && a[2] == l::SO_ERROR as u64 {
        let mut bytes = [0; 4];
        copy(a[4], &mut bytes, false)?;
        if u32::from_ne_bytes(bytes) == 4 {
            copy(a[3], &mut bytes, false)?;
            let error = i32::from_ne_bytes(bytes);
            if error != 0 {
                copy(a[3], &mut errno::translate(error).to_ne_bytes(), true)?;
            }
        }
    }
    Ok(result)
}

fn send_control(data: &mut [u8]) -> Result<(), i32> {
    let mut offset = 0;
    while offset + 16 <= data.len() {
        let remaining = data.len() - offset;
        let header = &mut data[offset..offset + 16];
        let size = u32::from_ne_bytes(header[..4].try_into().unwrap()) as usize;
        if size < 16 || size > remaining {
            return Err(errno::EINVAL);
        }
        if header[8..12] != 65535i32.to_ne_bytes() || header[12..16] != 1i32.to_ne_bytes() {
            return Err(42);
        }
        header[..8].copy_from_slice(&(size as u64).to_ne_bytes());
        header[8..12].copy_from_slice(&1i32.to_ne_bytes());
        offset += size.next_multiple_of(8);
    }
    Ok(())
}

fn message(a: Args, receive: bool) -> SyscallResult {
    let mut guest = [0; 48];
    copy(a[1], &mut guest, false)?;
    let word = |i| u64::from_ne_bytes(guest[i..i + 8].try_into().unwrap());
    let name = word(0);
    let capacity = word(8) as u32;
    let mut address = [0; 255];
    let mut msg: l::msghdr = unsafe { std::mem::zeroed() };
    if name != 0 {
        msg.msg_name = if receive {
            address.as_mut_ptr().cast()
        } else {
            input(&mut address, name, capacity)? as *mut _
        };
        msg.msg_namelen = if receive { 255 } else { capacity };
    }
    msg.msg_iov = word(16) as *mut _;
    msg.msg_iovlen = word(24) as u32 as usize;
    let ptr = word(32);
    let length = word(40) as u32 as usize;
    if length > 1024 * 1024 {
        return Err(errno::EINVAL);
    }
    let mut data = vec![0; length];
    if length > 0 {
        if !receive {
            copy(ptr, &mut data, false)?;
            send_control(&mut data)?;
        }
        msg.msg_control = data.as_mut_ptr().cast();
        msg.msg_controllen = length;
    }
    let number = if receive {
        l::SYS_recvmsg
    } else {
        l::SYS_sendmsg
    };
    let result = unsafe {
        linux::syscall(
            number,
            [
                a[0],
                &mut msg as *mut _ as u64,
                flags(a[2] as u32)?,
                0,
                0,
                0,
            ],
        )
    }?;
    if !receive {
        return Ok(result);
    }
    data.truncate(msg.msg_controllen);
    let mut descriptors = Vec::new();
    let mut offset = 0;
    while offset + 16 <= data.len() {
        let remaining = data.len() - offset;
        let header = &mut data[offset..offset + 16];
        let size = u64::from_ne_bytes(header[..8].try_into().unwrap()) as usize;
        if size < 16 || size > remaining {
            return Err(errno::EINVAL);
        }
        if header[8..12] == 1i32.to_ne_bytes() && header[12..16] == 1i32.to_ne_bytes() {
            header[8..12].copy_from_slice(&65535i32.to_ne_bytes());
            for fd in data[offset + 16..offset + size].chunks_exact(4) {
                descriptors.push(i32::from_ne_bytes(fd.try_into().unwrap()));
            }
        }
        offset += size.next_multiple_of(8);
    }
    let write = (|| {
        if name != 0 {
            let count = output(&mut address, name, capacity, msg.msg_namelen)?;
            guest[8..12].copy_from_slice(&count.to_ne_bytes());
        }
        if !data.is_empty() {
            copy(ptr, &mut data, true)?;
        }
        guest[40..44].copy_from_slice(&(data.len() as u32).to_ne_bytes());
        let f = msg.msg_flags as u32;
        let translated = (f & 7) | ((f & 32) >> 1) | ((f & 128) >> 4) | ((f & 8) << 2);
        guest[44..48].copy_from_slice(&translated.to_ne_bytes());
        copy(a[1], &mut guest, true)
    })();
    if write.is_err() {
        for fd in descriptors {
            unsafe {
                l::close(fd);
            }
        }
    }
    write?;
    Ok(result)
}

pub fn sendmsg(a: Args) -> SyscallResult {
    message(a, false)
}
pub fn recvmsg(a: Args) -> SyscallResult {
    message(a, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

    fn stream() -> OwnedFd {
        let fd = socket([2, 1, 0, 0, 0, 0]).unwrap().rax;
        unsafe { OwnedFd::from_raw_fd(fd as i32) }
    }

    #[test]
    fn loopback() {
        let server = stream();
        let fd = server.as_raw_fd() as u64;
        let mut address = [16u8, 2, 0, 0, 127, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0];
        let ptr = address.as_mut_ptr() as u64;
        let mut len = 16u32;
        let length = &mut len as *mut _ as u64;
        bind([fd, ptr, 16, 0, 0, 0]).unwrap();
        listen([fd, 1, 0, 0, 0, 0]).unwrap();
        getsockname([fd, ptr, length, 0, 0, 0]).unwrap();
        assert_eq!(&address[..2], &[16, 2]);
        let client = stream();
        let peer = client.as_raw_fd() as u64;
        connect([peer, ptr, 16, 0, 0, 0]).unwrap();
        let accepted = accept([fd, ptr, length, 0, 0, 0]).unwrap();
        let connection = unsafe { OwnedFd::from_raw_fd(accepted.rax as i32) };
        getpeername([connection.as_raw_fd() as u64, ptr, length, 0, 0, 0]).unwrap();
        assert_eq!(&address[..2], &[16, 2]);
        let mut value = 1i32;
        let option = &mut value as *mut _ as u64;
        setsockopt([peer, 65535, 8, option, 4, 0]).unwrap();
        let mut option_len = 4u32;
        let length = &mut option_len as *mut _ as u64;
        value = 0;
        getsockopt([peer, 65535, 8, option, length, 0]).unwrap();
        assert_eq!(value, 1);
        shutdown([peer, 1, 0, 0, 0, 0]).unwrap();
    }

    #[test]
    fn datagrams() {
        let mut pair = [0i32; 2];
        socketpair([1, 2, 0, pair.as_mut_ptr() as u64, 0, 0]).unwrap();
        let [sender, receiver] = pair.map(|fd| unsafe { OwnedFd::from_raw_fd(fd) });
        let tx = sender.as_raw_fd() as u64;
        let rx = receiver.as_raw_fd() as u64;
        let mut byte = 7u8;
        let ptr = &mut byte as *mut _ as u64;
        sendto([tx, ptr, 1, 0, 0, 0]).unwrap();
        byte = 0;
        recvfrom([rx, ptr, 1, 128, 0, 0]).unwrap();
        assert_eq!(byte, 7);
        let iov = [ptr, 1];
        let mut msg = [0, 0, iov.as_ptr() as u64, 1, 0, 0];
        let header = msg.as_mut_ptr() as u64;
        sendmsg([tx, header, 0, 0, 0, 0]).unwrap();
        byte = 0;
        recvmsg([rx, header, 128, 0, 0, 0]).unwrap();
        assert_eq!(byte, 7);
    }
}
