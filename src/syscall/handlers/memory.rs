use crate::syscall::{SyscallResult, errno::ENOSYS, linux};
use nix::libc::{self, SYS_madvise, SYS_munmap};

pub fn mmap(mut args: [u64; 6]) -> SyscallResult {
    let flags = args[3];
    let shift = flags >> 24;

    if flags & !0xff063013 != 0 || shift >= 63 {
        return Err(libc::EINVAL);
    }

    // MAP_GUARD reserves an inaccessible range for later MAP_FIXED mappings.
    if flags & 0x2000 != 0 && (args[2] != 0 || flags & 0x1003 != 0) {
        return Err(libc::EINVAL);
    }

    let sharing = match flags & 3 {
        1 => libc::MAP_SHARED,
        2 => libc::MAP_PRIVATE,
        0 if args[2] == 0 => libc::MAP_PRIVATE,
        _ => return Err(libc::EINVAL),
    };

    // MAP_NOCORE and MAP_PREFAULT_READ are advisory hints.
    args[3] = sharing as u64;

    if flags & 0x3000 != 0 {
        args[3] |= libc::MAP_ANONYMOUS as u64;
    }

    if flags & 0x10 != 0 {
        args[3] |= libc::MAP_FIXED as u64;
    }

    let page = crate::page_size();
    if page == 0 || args[1] == 0 {
        return Err(libc::EINVAL);
    }

    let alignment = 1u64 << shift;
    if alignment <= page {
        return unsafe { linux::syscall(libc::SYS_mmap, args) };
    }

    if flags & 0x10 != 0 || flags & 0x3000 == 0 {
        return Err(libc::EINVAL);
    }

    let length = args[1].checked_add(page - 1).ok_or(libc::EINVAL)? & !(page - 1);
    args[1] = length.checked_add(alignment - page).ok_or(libc::EINVAL)?;
    let mut mapping = unsafe { linux::syscall(libc::SYS_mmap, args) }?;
    let start = mapping.rax;
    let aligned = start.next_multiple_of(alignment);

    for (address, size) in [
        (start, aligned - start),
        (aligned + length, start + args[1] - aligned - length),
    ] {
        if size != 0 {
            unsafe { linux::syscall(libc::SYS_munmap, [address, size, 0, 0, 0, 0]) }?;
        }
    }

    mapping.rax = aligned;
    Ok(mapping)
}

pub fn mprotect(args: [u64; 6]) -> SyscallResult {
    if args[2] & !7 != 0 {
        return Err(libc::EINVAL);
    }

    unsafe { linux::syscall(libc::SYS_mprotect, args) }
}

pub fn munmap(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_munmap, args) }
}

pub fn minherit(mut args: [u64; 6]) -> SyscallResult {
    const INHERIT_ZERO: u64 = 3;

    if args[2] != INHERIT_ZERO {
        return Err(ENOSYS);
    }

    args[2] = libc::MADV_WIPEONFORK as u64;

    unsafe { linux::syscall(SYS_madvise, args) }
}
