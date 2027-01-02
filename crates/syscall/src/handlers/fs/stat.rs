use nix::libc;

use super::write_bytes;
use crate::{SyscallResult, flags, guest::copy, linux};

pub fn fstat(args: [u64; 6]) -> SyscallResult {
    let [fd, address, ..] = args;
    statx(fd, c"".as_ptr() as u64, libc::AT_EMPTY_PATH as u64, address)
}

pub fn chmod(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_chmod, args) }
}

pub fn chown(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_chown, args) }
}

pub fn fchmod(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_fchmod, args) }
}

pub fn fchown(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_fchown, args) }
}

pub fn lchown(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_lchown, args) }
}

pub fn lchmod([path, mode, ..]: [u64; 6]) -> SyscallResult {
    unsafe {
        linux::syscall(
            libc::SYS_fchmodat2,
            [
                libc::AT_FDCWD as u64,
                path,
                mode,
                libc::AT_SYMLINK_NOFOLLOW as u64,
                0,
                0,
            ],
        )
    }
}

pub fn fchmodat(mut args: [u64; 6]) -> SyscallResult {
    args[0] = flags::fstatat::dirfd_to_linux(args[0] as i32) as u64;
    args[3] = flags::fstatat::to_linux(args[3] as u32)? as u64;

    unsafe { linux::syscall(libc::SYS_fchmodat2, args) }
}

pub fn fchownat(mut args: [u64; 6]) -> SyscallResult {
    args[0] = flags::fstatat::dirfd_to_linux(args[0] as i32) as u64;
    args[4] = flags::fstatat::to_linux(args[4] as u32)? as u64;

    unsafe { linux::syscall(libc::SYS_fchownat, args) }
}

pub fn fstatat(args: [u64; 6]) -> SyscallResult {
    let [fd, path, address, options, ..] = args;
    let fd = flags::fstatat::dirfd_to_linux(fd as i32) as u64;
    let options = flags::fstatat::to_linux(options as u32)? as u64;

    statx(fd, path, options, address)
}

fn statx(fd: u64, path: u64, options: u64, address: u64) -> SyscallResult {
    let mask = libc::STATX_BASIC_STATS | libc::STATX_BTIME;
    let mut host = std::mem::MaybeUninit::<libc::statx>::uninit();

    let host = unsafe {
        linux::syscall(
            libc::SYS_statx,
            [fd, path, options, mask as u64, host.as_mut_ptr() as u64, 0],
        )?;
        host.assume_init()
    };

    copy_stat(address, host)
}

#[repr(C)]
struct FreeBsdStat {
    dev: u64,
    ino: u64,
    nlink: u64,
    mode: u16,
    padding: u16,
    uid: u32,
    gid: u32,
    padding2: u32,
    rdev: u64,
    atime: libc::timespec,
    mtime: libc::timespec,
    ctime: libc::timespec,
    st_birthtim: libc::timespec,
    size: i64,
    blocks: i64,
    blksize: i32,
    flags: u32,
    generation: u64,
    spare: [u64; 10],
}

// FreeBSD sys/types.h encodes dev_t as MMMmmmMm, from high to low bytes.
fn freebsd_makedev(major: u32, minor: u32) -> u64 {
    let major = u64::from(major);
    let minor = u64::from(minor);

    ((major & 0xffffff00) << 32)
        | ((major & 0xff) << 8)
        | ((minor & 0xff00) << 24)
        | (minor & 0xffff00ff)
}

fn copy_stat(address: u64, host: libc::statx) -> SyscallResult {
    let mut value = [0; size_of::<FreeBsdStat>()];
    macro_rules! write_field {
        ($field:ident, $data:expr) => {
            write_bytes(
                &mut value,
                std::mem::offset_of!(FreeBsdStat, $field),
                &$data.to_ne_bytes(),
            )
        };
    }

    write_field!(dev, freebsd_makedev(host.stx_dev_major, host.stx_dev_minor));
    write_field!(ino, host.stx_ino);
    write_field!(nlink, u64::from(host.stx_nlink));
    write_field!(mode, host.stx_mode);
    write_field!(uid, host.stx_uid);
    write_field!(gid, host.stx_gid);
    write_field!(
        rdev,
        freebsd_makedev(host.stx_rdev_major, host.stx_rdev_minor)
    );
    write_field!(size, host.stx_size);
    write_field!(blocks, host.stx_blocks);
    write_field!(blksize, host.stx_blksize);

    for (offset, time) in [
        (std::mem::offset_of!(FreeBsdStat, atime), host.stx_atime),
        (std::mem::offset_of!(FreeBsdStat, mtime), host.stx_mtime),
        (std::mem::offset_of!(FreeBsdStat, ctime), host.stx_ctime),
        (
            std::mem::offset_of!(FreeBsdStat, st_birthtim),
            host.stx_btime,
        ),
    ] {
        if offset == std::mem::offset_of!(FreeBsdStat, st_birthtim)
            && host.stx_mask & libc::STATX_BTIME == 0
        {
            continue;
        }

        write_bytes(&mut value, offset, &time.tv_sec.to_ne_bytes());
        write_bytes(
            &mut value,
            offset + std::mem::offset_of!(libc::timespec, tv_nsec),
            &i64::from(time.tv_nsec).to_ne_bytes(),
        );
    }

    copy(address, &mut value, true)
}
