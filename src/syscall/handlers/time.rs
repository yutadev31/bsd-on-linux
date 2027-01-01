use nix::libc;

use crate::syscall::{SyscallResult, errno, guest::copy, linux};

pub fn clock_gettime(mut args: [u64; 6]) -> SyscallResult {
    let clock = args[0] as i32;
    args[0] = match clock {
        0 => libc::CLOCK_REALTIME,
        4 | 5 | 8 | 11 => libc::CLOCK_MONOTONIC,
        7 | 10 => libc::CLOCK_REALTIME_COARSE,
        9 | 12 => libc::CLOCK_MONOTONIC_COARSE,
        14 => libc::CLOCK_THREAD_CPUTIME_ID,
        15 => libc::CLOCK_PROCESS_CPUTIME_ID,
        _ => return Err(errno::EINVAL),
    } as u64;

    if clock == 10 {
        let output = args[1];
        let mut time = [0u8; 16];
        args[1] = time.as_mut_ptr() as u64;
        unsafe { linux::syscall(libc::SYS_clock_gettime, args) }?;
        time[8..].fill(0);
        return copy(output, &mut time, true);
    }

    unsafe { linux::syscall(libc::SYS_clock_gettime, args) }
}

pub fn gettimeofday(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_gettimeofday, args) }
}

pub fn nanosleep(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_nanosleep, args) }
}
