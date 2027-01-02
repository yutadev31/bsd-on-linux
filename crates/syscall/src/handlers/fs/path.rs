use std::mem;

use nix::libc;

use crate::{SyscallResult, errno, flags, linux};

pub fn link(args: [u64; 6]) -> SyscallResult {
    linkat([
        libc::AT_FDCWD as u64,
        args[0],
        libc::AT_FDCWD as u64,
        args[1],
        flags::linkat::AT_SYMLINK_FOLLOW as u64,
        0,
    ])
}

pub fn symlink(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_symlink, args) }
}

pub fn linkat(mut args: [u64; 6]) -> SyscallResult {
    let [source_fd, _, target_fd, _, options, _] = &mut args;
    *source_fd = flags::fstatat::dirfd_to_linux(*source_fd as i32) as u64;
    *target_fd = flags::fstatat::dirfd_to_linux(*target_fd as i32) as u64;
    *options = flags::linkat::to_linux(*options as u32)? as u64;

    unsafe { linux::syscall(libc::SYS_linkat, args) }
}

pub fn symlinkat(mut args: [u64; 6]) -> SyscallResult {
    args[1] = flags::fstatat::dirfd_to_linux(args[1] as i32) as u64;

    unsafe { linux::syscall(libc::SYS_symlinkat, args) }
}

pub fn access(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_access, args) }
}

pub fn readlink(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_readlink, args) }
}

pub fn mkdir(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_mkdir, args) }
}

pub fn rmdir(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_rmdir, args) }
}

pub fn renameat(mut args: [u64; 6]) -> SyscallResult {
    let [source_fd, _, target_fd, ..] = &mut args;
    *source_fd = flags::fstatat::dirfd_to_linux(*source_fd as i32) as u64;
    *target_fd = flags::fstatat::dirfd_to_linux(*target_fd as i32) as u64;

    unsafe { linux::syscall(libc::SYS_renameat, args) }
}

pub fn unlinkat(mut args: [u64; 6]) -> SyscallResult {
    const AT_REMOVEDIR: u32 = 0x800;

    args[0] = flags::fstatat::dirfd_to_linux(args[0] as i32) as u64;
    args[2] = match args[2] as u32 {
        0 => 0,
        AT_REMOVEDIR => libc::AT_REMOVEDIR as u64,
        _ => return Err(errno::EINVAL),
    };

    unsafe { linux::syscall(libc::SYS_unlinkat, args) }
}

pub fn pathconf(args: [u64; 6]) -> SyscallResult {
    acl_pathconf(args, libc::SYS_stat)
}

pub fn lpathconf(args: [u64; 6]) -> SyscallResult {
    acl_pathconf(args, libc::SYS_lstat)
}

fn acl_pathconf(args: [u64; 6], stat_syscall: i64) -> SyscallResult {
    const PC_ACL_NFS4: i32 = 64;

    if args[1] as i32 != PC_ACL_NFS4 {
        return Err(errno::EINVAL);
    }

    let mut stat = mem::MaybeUninit::<libc::stat>::uninit();
    unsafe {
        linux::syscall(
            stat_syscall,
            [args[0], stat.as_mut_ptr() as u64, 0, 0, 0, 0],
        )?;
    }

    // The compatibility layer does not expose NFSv4 ACLs.
    Ok(crate::SyscallReturn { rax: 0, rdx: None })
}

pub fn unlink(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_unlink, args) }
}

pub fn rename(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_rename, args) }
}
