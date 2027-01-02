use nix::libc;

use super::write_bytes;
use crate::{SyscallResult, errno, guest::copy, linux};

#[repr(C)]
struct LinuxDirent {
    ino: u64,
    cookie: u64,
    length: u16,
    kind: u8,
    name: [u8; 0],
}

#[repr(C)]
struct FreeBsdDirent {
    ino: u64,
    cookie: u64,
    length: u16,
    kind: u8,
    padding: u8,
    name_length: u16,
    padding2: u16,
    name: [u8; 0],
}

pub fn getdirentries(args: [u64; 6]) -> SyscallResult {
    const BUFFER_SIZE: usize = 8192;
    const NAME_OFFSET: usize = std::mem::offset_of!(FreeBsdDirent, name);

    let [fd, address, capacity, base, ..] = args;
    let position =
        unsafe { linux::syscall(libc::SYS_lseek, [fd, 0, libc::SEEK_CUR as u64, 0, 0, 0]) }?.rax;
    let mut entries = [0u8; BUFFER_SIZE];
    let count = unsafe {
        linux::syscall(
            libc::SYS_getdents64,
            [
                fd,
                entries.as_mut_ptr() as u64,
                entries.len() as u64,
                0,
                0,
                0,
            ],
        )
    }?
    .rax as usize;

    let mut output = Vec::with_capacity(count);
    let mut remaining = &entries[..count];
    let mut cookie = position;

    while !remaining.is_empty() {
        let length_offset = std::mem::offset_of!(LinuxDirent, length);
        let length = u16::from_ne_bytes(
            remaining[length_offset..][..size_of::<u16>()]
                .try_into()
                .unwrap(),
        ) as usize;
        let record = &remaining[..length];
        let name = &record[std::mem::offset_of!(LinuxDirent, name)..];
        let size = name.iter().position(|&byte| byte == 0).ok_or(errno::EIO)?;
        let padded = (NAME_OFFSET + size + 1).next_multiple_of(align_of::<FreeBsdDirent>());
        let start = output.len();

        if (start + padded) as u64 > capacity {
            unsafe {
                linux::syscall(
                    libc::SYS_lseek,
                    [fd, cookie, libc::SEEK_SET as u64, 0, 0, 0],
                )
            }?;
            if start == 0 {
                return Err(errno::EINVAL);
            }
            break;
        }

        output.resize(start + padded, 0);
        let entry = &mut output[start..];
        let prefix = std::mem::offset_of!(LinuxDirent, length);
        entry[..prefix].copy_from_slice(&record[..prefix]);
        write_bytes(
            entry,
            std::mem::offset_of!(FreeBsdDirent, length),
            &(padded as u16).to_ne_bytes(),
        );
        entry[std::mem::offset_of!(FreeBsdDirent, kind)] =
            record[std::mem::offset_of!(LinuxDirent, kind)];
        write_bytes(
            entry,
            std::mem::offset_of!(FreeBsdDirent, name_length),
            &(size as u16).to_ne_bytes(),
        );
        write_bytes(entry, NAME_OFFSET, &name[..size]);

        let cookie_offset = std::mem::offset_of!(LinuxDirent, cookie);
        cookie = u64::from_ne_bytes(record[cookie_offset..prefix].try_into().unwrap());
        remaining = &remaining[length..];
    }

    if base != 0 {
        copy(base, &mut position.to_ne_bytes(), true)?;
    }

    if !output.is_empty() {
        copy(address, &mut output, true)?;
    }

    errno::from_linux(output.len() as u64)
}

pub fn getcwd(args: [u64; 6]) -> SyscallResult {
    let size = args[1] as u32;
    if size < 2 {
        return Err(errno::EINVAL);
    }

    // Linux returns the byte count including the terminator. FreeBSD returns zero.
    unsafe { linux::syscall(libc::SYS_getcwd, [args[0], size.into(), 0, 0, 0, 0]) }?;
    errno::from_linux(0)
}

pub fn chdir(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_chdir, args) }
}

pub fn fchdir(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_fchdir, args) }
}
