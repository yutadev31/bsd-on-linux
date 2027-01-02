use nix::libc;

use super::signal;
use crate::{SyscallResult, errno, guest::copy, linux};

pub(super) fn wait_mask(address: u64, saved: &libc::sigset_t) -> Result<u64, i32> {
    // The SIGSYS handler runs with a different mask from the interrupted guest.
    if address == 0 {
        return Ok(unsafe { *std::ptr::from_ref(saved).cast::<u64>() });
    }

    let mut bytes = [0; 16];
    copy(address, &mut bytes, false)?;
    Ok(signal::host_mask(&bytes))
}

// Linux writes the remaining time back even on interruption.
fn timeout(address: u64, timeval: bool) -> Result<Option<[i64; 2]>, i32> {
    if address == 0 {
        return Ok(None);
    }

    let mut bytes = [0; 16];
    copy(address, &mut bytes, false)?;
    let seconds = i64::from_ne_bytes(bytes[..8].try_into().unwrap());
    let mut fraction = i64::from_ne_bytes(bytes[8..].try_into().unwrap());

    if timeval {
        if !(0..1_000_000).contains(&fraction) {
            return Err(errno::EINVAL);
        }

        fraction *= 1000;
    }

    Ok(Some([seconds, fraction]))
}

pub fn select(mut args: [u64; 6], saved: &libc::sigset_t) -> SyscallResult {
    args[5] = 0;
    select_wait(args, saved, true)
}

pub fn pselect(args: [u64; 6], saved: &libc::sigset_t) -> SyscallResult {
    select_wait(args, saved, false)
}

fn select_wait(mut args: [u64; 6], saved: &libc::sigset_t, timeval: bool) -> SyscallResult {
    let mut time = timeout(args[4], timeval)?;
    let mask = wait_mask(args[5], saved)?;
    let signal_arg = [&mask as *const u64 as u64, 8];

    args[4] = time.as_mut().map_or(0, |value| value.as_mut_ptr() as u64);
    args[5] = signal_arg.as_ptr() as u64;

    unsafe { linux::syscall(libc::SYS_pselect6, args) }
}

pub fn poll(mut args: [u64; 6], saved: &libc::sigset_t) -> SyscallResult {
    let milliseconds = args[2] as i32;
    let time = match milliseconds {
        -1 => None,
        0.. => Some([
            i64::from(milliseconds / 1000),
            i64::from(milliseconds % 1000) * 1_000_000,
        ]),
        _ => return Err(errno::EINVAL),
    };

    args[3] = 0;
    poll_wait(args, saved, time)
}

pub fn ppoll(args: [u64; 6], saved: &libc::sigset_t) -> SyscallResult {
    poll_wait(args, saved, timeout(args[2], false)?)
}

fn poll_wait(args: [u64; 6], saved: &libc::sigset_t, mut time: Option<[i64; 2]>) -> SyscallResult {
    let count = args[1] as u32;
    let mask = wait_mask(args[3], saved)?;

    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };

    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        return Err(errno::translate(nix::errno::Errno::last_raw()));
    }

    if u64::from(count) > limit.rlim_cur {
        return Err(errno::EINVAL);
    }

    let size = count as usize * 8;
    let mut descriptors = Vec::new();
    descriptors
        .try_reserve_exact(size)
        .map_err(|_| errno::translate(libc::ENOMEM))?;
    descriptors.resize(size, 0);

    // FreeBSD POLLWRBAND occupies the Linux POLLWRNORM bit.
    const WRBAND: i16 = 0x100;

    let mut original_events = Vec::new();
    original_events
        .try_reserve_exact(count as usize)
        .map_err(|_| errno::translate(libc::ENOMEM))?;

    if count != 0 {
        copy(args[0], &mut descriptors, false)?;

        for fd in descriptors.chunks_exact_mut(8) {
            let events = i16::from_ne_bytes([fd[4], fd[5]]);
            original_events.push(events);
            let mut host = events & 0xff;

            if events & WRBAND != 0 {
                host |= libc::POLLWRBAND;
            }

            fd[4..6].copy_from_slice(&host.to_ne_bytes());
        }
    }

    let result = unsafe {
        linux::syscall(
            libc::SYS_ppoll,
            [
                descriptors.as_mut_ptr() as u64,
                u64::from(count),
                time.as_mut().map_or(0, |value| value.as_mut_ptr() as u64),
                &mask as *const u64 as u64,
                8,
                0,
            ],
        )
    }?;

    for (fd, original) in descriptors.chunks_exact_mut(8).zip(original_events) {
        let events = i16::from_ne_bytes([fd[6], fd[7]]);
        let mut guest = events & 0xff;

        if events & libc::POLLWRBAND != 0 {
            guest |= WRBAND;
        }

        fd[4..6].copy_from_slice(&original.to_ne_bytes());
        fd[6..8].copy_from_slice(&guest.to_ne_bytes());
    }

    if count != 0 {
        copy(args[0], &mut descriptors, true)?;
    }

    Ok(result)
}
