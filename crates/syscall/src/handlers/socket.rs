use std::mem;

use crate::{SyscallResult, errno, flags::socket, guest::copy, linux};
use nix::libc;

type Args = [u64; 6];
type Address = [u8; 255];

fn create(number: i64, mut args: Args) -> SyscallResult {
    args[0] = socket::family_to_linux(args[0] as u32)? as u64;
    args[1] = socket::type_to_linux(args[1] as u32)?;

    unsafe { linux::syscall(number, args) }
}

pub fn socket(args: Args) -> SyscallResult {
    create(libc::SYS_socket, args)
}

pub fn socketpair(args: Args) -> SyscallResult {
    create(libc::SYS_socketpair, args)
}

pub fn listen(args: Args) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_listen, args) }
}

pub fn shutdown(args: Args) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_shutdown, args) }
}

fn input(buf: &mut Address, ptr: u64, len: u32) -> Result<u64, i32> {
    if !(2..=255).contains(&len) {
        return Err(errno::EINVAL);
    }

    copy(ptr, &mut buf[..len as usize], false)?;

    let domain = socket::family_to_linux(buf[1].into())?;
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

    buf[1] = socket::family_from_linux(buf[0]);
    buf[0] = size as u8;

    let count = size.min(capacity);

    if count > 0 {
        copy(ptr, &mut buf[..count as usize], true)?;
    }

    Ok(count)
}

fn send(number: i64, mut args: Args, index: usize) -> SyscallResult {
    let mut buf = [0; 255];

    if args[index] != 0 {
        args[index] = input(&mut buf, args[index], args[index + 1] as u32)?;
    }

    unsafe { linux::syscall(number, args) }
}

pub fn bind(args: Args) -> SyscallResult {
    send(libc::SYS_bind, args, 1)
}

pub fn connect(args: Args) -> SyscallResult {
    send(libc::SYS_connect, args, 1)
}

pub fn sendto(mut args: Args) -> SyscallResult {
    args[3] = socket::message_to_linux(args[3] as u32)?;

    send(libc::SYS_sendto, args, 4)
}

fn receive(number: i64, mut args: Args, index: usize) -> SyscallResult {
    let (ptr, length) = (args[index], args[index + 1]);

    if ptr == 0 && matches!(number, libc::SYS_accept | libc::SYS_recvfrom) {
        args[index + 1] = 0;
        return unsafe { linux::syscall(number, args) };
    }

    let mut capacity = [0; 4];
    copy(length, &mut capacity, false)?;

    let mut buf = [0; 255];
    let mut len = 255u32;
    args[index] = buf.as_mut_ptr() as u64;
    args[index + 1] = &mut len as *mut u32 as u64;

    let result = unsafe { linux::syscall(number, args) }?;

    let write = (|| {
        let count = output(&mut buf, ptr, u32::from_ne_bytes(capacity), len)?;
        copy(length, &mut count.to_ne_bytes(), true)
    })();

    if write.is_err() && number == libc::SYS_accept {
        unsafe {
            libc::close(result.rax as i32);
        }
    }

    write?;

    Ok(result)
}

pub fn accept(args: Args) -> SyscallResult {
    receive(libc::SYS_accept, args, 1)
}

pub fn getsockname(args: Args) -> SyscallResult {
    receive(libc::SYS_getsockname, args, 1)
}

pub fn getpeername(args: Args) -> SyscallResult {
    receive(libc::SYS_getpeername, args, 1)
}

pub fn recvfrom(mut args: Args) -> SyscallResult {
    args[3] = socket::message_to_linux(args[3] as u32)?;

    receive(libc::SYS_recvfrom, args, 4)
}

pub fn setsockopt(mut args: Args) -> SyscallResult {
    (args[1], args[2]) = socket::option_to_linux(args[1] as i32, args[2] as i32)?;

    unsafe { linux::syscall(libc::SYS_setsockopt, args) }
}

pub fn getsockopt(mut args: Args) -> SyscallResult {
    (args[1], args[2]) = socket::option_to_linux(args[1] as i32, args[2] as i32)?;

    let result = unsafe { linux::syscall(libc::SYS_getsockopt, args) }?;

    if args[1] == 1 && args[2] == libc::SO_ERROR as u64 {
        let mut bytes = [0; 4];
        copy(args[4], &mut bytes, false)?;

        if u32::from_ne_bytes(bytes) == 4 {
            copy(args[3], &mut bytes, false)?;

            let error = i32::from_ne_bytes(bytes);

            if error != 0 {
                copy(args[3], &mut errno::translate(error).to_ne_bytes(), true)?;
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

fn message(args: Args, receive: bool) -> SyscallResult {
    let mut guest = [0; 48];
    copy(args[1], &mut guest, false)?;

    let word = |i| u64::from_ne_bytes(guest[i..i + 8].try_into().unwrap());
    let name = word(0);
    let capacity = word(8) as u32;

    let mut address = [0; 255];
    let mut msg: libc::msghdr = unsafe { mem::zeroed() };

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
        libc::SYS_recvmsg
    } else {
        libc::SYS_sendmsg
    };

    let result = unsafe {
        linux::syscall(
            number,
            [
                args[0],
                &mut msg as *mut _ as u64,
                socket::message_to_linux(args[2] as u32)?,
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

        let translated = socket::message_from_linux(f);
        guest[44..48].copy_from_slice(&translated.to_ne_bytes());

        copy(args[1], &mut guest, true)
    })();

    if write.is_err() {
        for fd in descriptors {
            unsafe {
                libc::close(fd);
            }
        }
    }

    write?;

    Ok(result)
}

pub fn sendmsg(args: Args) -> SyscallResult {
    message(args, false)
}

pub fn recvmsg(args: Args) -> SyscallResult {
    message(args, true)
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
