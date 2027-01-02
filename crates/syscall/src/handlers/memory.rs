use crate::{SyscallResult, errno::ENOSYS, linux};
use nix::libc::{self, SYS_madvise, SYS_munmap};
use std::sync::atomic::Ordering;

pub fn mmap(mut args: [u64; 6]) -> SyscallResult {
    let page = crate::PAGE_SIZE.load(Ordering::Relaxed);
    if page == 0 || args[1] == 0 {
        return Err(libc::EINVAL);
    }

    let (flags, alignment) = crate::flags::mmap::to_linux(args[3], args[2], page)?;
    args[3] = flags;

    if alignment <= page {
        return unsafe { linux::syscall(libc::SYS_mmap, args) };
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

pub fn mprotect(mut args: [u64; 6]) -> SyscallResult {
    if args[2] & !7 != 0 {
        return Err(libc::EINVAL);
    }

    round_page_range(&mut args)?;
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

    round_page_range(&mut args)?;
    args[2] = libc::MADV_WIPEONFORK as u64;

    unsafe { linux::syscall(SYS_madvise, args) }
}

fn round_page_range(args: &mut [u64; 6]) -> Result<(), i32> {
    let page = crate::PAGE_SIZE.load(Ordering::Relaxed);
    let offset = args[0] % page;
    args[0] -= offset;
    args[1] = args[1]
        .checked_add(offset)
        .and_then(|length| length.checked_next_multiple_of(page))
        .ok_or(libc::EINVAL)?;
    args[0].checked_add(args[1]).ok_or(libc::EINVAL)?;

    Ok(())
}
