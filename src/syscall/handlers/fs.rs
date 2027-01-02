use nix::libc::{self, SYS_close, SYS_open, SYS_read, SYS_write, SYS_writev};

use crate::{
    flags,
    syscall::{SyscallResult, errno, guest::copy, linux},
};

pub fn read(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_read, args) }
}

pub fn write(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_write, args) }
}

pub fn pread(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_pread64, args) }
}

pub fn pwrite(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_pwrite64, args) }
}

pub fn lseek(mut args: [u64; 6]) -> SyscallResult {
    args[2] = match args[2] as i32 {
        0 => libc::SEEK_SET,
        1 => libc::SEEK_CUR,
        2 => libc::SEEK_END,
        3 => libc::SEEK_HOLE,
        4 => libc::SEEK_DATA,
        _ => return Err(errno::EINVAL),
    } as u64;

    unsafe { linux::syscall(libc::SYS_lseek, args) }
}

pub fn ftruncate(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_ftruncate, args) }
}

pub fn open(mut args: [u64; 6]) -> SyscallResult {
    args[1] = flags::open::to_linux(args[1] as u32)? as u64;

    let result = unsafe { linux::syscall(SYS_open, args) };
    translate_open_error(result, libc::AT_FDCWD as u64, args[0], args[1])
}

pub fn openat(mut args: [u64; 6]) -> SyscallResult {
    let [dirfd, _, options, ..] = &mut args;
    *dirfd = flags::fstatat::dirfd_to_linux(*dirfd as i32) as u64;
    *options = flags::open::to_linux(*options as u32)? as u64;

    let result = unsafe { linux::syscall(libc::SYS_openat, args) };
    translate_open_error(result, args[0], args[1], args[2])
}

fn translate_open_error(result: SyscallResult, dirfd: u64, path: u64, flags: u64) -> SyscallResult {
    if !matches!(result, Err(errno::ELOOP)) || flags as i32 & libc::O_NOFOLLOW == 0 {
        return result;
    }

    // Linux also returns ELOOP for cycles in intermediate path components.
    let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
    let lookup = [
        dirfd,
        path,
        stat.as_mut_ptr() as u64,
        libc::AT_SYMLINK_NOFOLLOW as u64,
        0,
        0,
    ];
    unsafe { linux::syscall(libc::SYS_newfstatat, lookup)? };
    let mode = unsafe { stat.assume_init() }.st_mode;
    if mode & libc::S_IFMT == libc::S_IFLNK {
        return Err(errno::EMLINK);
    }

    result
}

pub fn close(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_close, args) }
}

pub fn dup(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_dup, args) }
}

pub fn dup2(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_dup2, args) }
}

pub fn fcntl(mut args: [u64; 6]) -> SyscallResult {
    let command = args[1] as i32;
    let value = args[2] as i32;

    args[1] = match command {
        0 => libc::F_DUPFD,
        1 => libc::F_GETFD,
        2 => {
            if value & 4 != 0 {
                return Err(errno::EOPNOTSUPP);
            }

            libc::F_SETFD
        }
        3 => libc::F_GETFL,
        4 => {
            // Only mutable status flags participate in F_SETFL.
            args[2] = flags::open::to_linux(value as u32 & 0x1004c)? as u64;
            libc::F_SETFL
        }
        5 => libc::F_GETOWN,
        6 => libc::F_SETOWN,
        10 => return dup2(args),
        7 | 11..=13 => return record_lock(args, command),
        17 => libc::F_DUPFD_CLOEXEC,
        18 => {
            if args[0] as i32 == value {
                args[1] = libc::F_SETFD as u64;
                args[2] = libc::FD_CLOEXEC as u64;
                let mut result = unsafe { linux::syscall(libc::SYS_fcntl, args) }?;
                result.rax = value as u64;
                return Ok(result);
            }

            args[2] = libc::O_CLOEXEC as u64;
            return unsafe { linux::syscall(libc::SYS_dup3, args) };
        }
        19 => libc::F_ADD_SEALS,
        20 => libc::F_GET_SEALS,
        8..=9 | 14..=16 | 21..=24 => return Err(errno::EOPNOTSUPP),
        _ => return Err(errno::EINVAL),
    } as u64;

    let mut result = unsafe { linux::syscall(libc::SYS_fcntl, args) }?;

    if command == 3 {
        result.rax = flags::open::status_to_freebsd(result.rax as i32) as u64;
    }

    Ok(result)
}

fn record_lock(mut args: [u64; 6], command: i32) -> SyscallResult {
    let address = args[2];
    let mut storage = [0; 32];
    let bytes = &mut storage[..if command == 7 { 24 } else { 32 }];
    copy(address, bytes, false)?;

    // FreeBSD amd64 puts the offsets before the lock type and whence.
    let mut lock: libc::flock = unsafe { std::mem::zeroed() };
    lock.l_start = i64::from_ne_bytes(bytes[..8].try_into().unwrap());
    lock.l_len = i64::from_ne_bytes(bytes[8..16].try_into().unwrap());
    lock.l_type = match i16::from_ne_bytes([bytes[20], bytes[21]]) {
        1 => libc::F_RDLCK,
        2 => libc::F_UNLCK,
        3 => libc::F_WRLCK,
        _ => return Err(errno::EINVAL),
    } as i16;
    lock.l_whence = i16::from_ne_bytes([bytes[22], bytes[23]]);

    args[1] = match command {
        7 | 11 => libc::F_GETLK,
        12 => libc::F_SETLK,
        _ => libc::F_SETLKW,
    } as u64;
    args[2] = &mut lock as *mut libc::flock as u64;

    let result = unsafe { linux::syscall(libc::SYS_fcntl, args) }?;

    if args[1] == libc::F_GETLK as u64 {
        let kind: i16 = match lock.l_type as i32 {
            libc::F_RDLCK => 1,
            libc::F_UNLCK => 2,
            libc::F_WRLCK => 3,
            _ => return Err(errno::EINVAL),
        };

        bytes[20..22].copy_from_slice(&kind.to_ne_bytes());

        if kind != 2 {
            bytes[..8].copy_from_slice(&lock.l_start.to_ne_bytes());
            bytes[8..16].copy_from_slice(&lock.l_len.to_ne_bytes());
            bytes[16..20].copy_from_slice(&lock.l_pid.to_ne_bytes());
            bytes[22..24].copy_from_slice(&lock.l_whence.to_ne_bytes());
            if command == 11 {
                bytes[24..28].fill(0);
            }
        }

        copy(address, bytes, true)?;
    }

    Ok(result)
}

pub fn pipe2(mut args: [u64; 6]) -> SyscallResult {
    let options = args[1] as u32;

    if options & !(0x0000_0004 | 0x0010_0000) != 0 {
        return Err(errno::EINVAL);
    }

    args[1] = flags::open::to_linux(options)? as u64;

    // Linux closes both descriptors if copying the pair to the guest fails.
    unsafe { linux::syscall(libc::SYS_pipe2, args) }
}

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

    let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
    unsafe {
        linux::syscall(
            stat_syscall,
            [args[0], stat.as_mut_ptr() as u64, 0, 0, 0, 0],
        )?;
    }

    // The compatibility layer does not expose NFSv4 ACLs.
    Ok(crate::syscall::SyscallReturn { rax: 0, rdx: None })
}

pub fn unlink(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_unlink, args) }
}

pub fn rename(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(libc::SYS_rename, args) }
}

pub fn writev(args: [u64; 6]) -> SyscallResult {
    unsafe { linux::syscall(SYS_writev, args) }
}

pub fn copy_file_range(args: [u64; 6]) -> SyscallResult {
    if args[5] as u32 != 0 {
        return Err(errno::EINVAL);
    }

    match unsafe { linux::syscall(libc::SYS_copy_file_range, args) } {
        // FreeBSD reports unsupported file types as EINVAL.
        Err(error) if error == libc::EXDEV || error == errno::EOPNOTSUPP => Err(errno::EINVAL),
        result => result,
    }
}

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

fn write_bytes(buffer: &mut [u8], offset: usize, bytes: &[u8]) {
    buffer[offset..offset + bytes.len()].copy_from_slice(bytes);
}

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

pub fn ioctl(mut args: [u64; 6]) -> SyscallResult {
    // FreeBSD _IO, _IOR and _IOW encode direction and payload size.
    let request = match args[1] {
        0x2000_6601 => libc::FIOCLEX,
        0x2000_6602 => libc::FIONCLEX,
        0x4004_667f => libc::FIONREAD,
        0x8004_667e => libc::FIONBIO,
        0x4004_6677 => libc::TIOCOUTQ, // FIONWRITE
        0x802c_7414 => return set_termios(args[0], args[2], libc::TCSANOW),
        0x802c_7415 => return set_termios(args[0], args[2], libc::TCSADRAIN),
        0x802c_7416 => return set_termios(args[0], args[2], libc::TCSAFLUSH),
        0x402c_7413 => return get_termios(args[0], args[2]), // TIOCGETA
        0x2000_740d => libc::TIOCEXCL,
        0x2000_740e => libc::TIOCNXCL,
        0x2000_7461 => {
            args[2] = 0;
            libc::TIOCSCTTY
        }
        0x4004_7463 => libc::TIOCGSID,
        0x8008_7467 => libc::TIOCSWINSZ,
        0x4008_7468 => libc::TIOCGWINSZ,
        0x4004_7473 => libc::TIOCOUTQ,
        0x8004_7476 => libc::TIOCSPGRP,
        0x4004_7477 => libc::TIOCGPGRP,
        _ => {
            unsafe {
                linux::syscall(libc::SYS_fcntl, [args[0], libc::F_GETFD as u64, 0, 0, 0, 0])?
            };
            return Err(libc::ENOTTY);
        }
    };

    args[1] = request;
    unsafe { linux::syscall(libc::SYS_ioctl, args) }
}

const LOCAL_FLAGS: [(u32, u32); 15] = [
    (libc::ECHOKE, 0),
    (libc::ECHOE, 1),
    (libc::ECHOK, 2),
    (libc::ECHO, 3),
    (libc::ECHONL, 4),
    (libc::ECHOPRT, 5),
    (libc::ECHOCTL, 6),
    (libc::ISIG, 7),
    (libc::ICANON, 8),
    (libc::IEXTEN, 10),
    (libc::EXTPROC, 11),
    (libc::TOSTOP, 22),
    (libc::FLUSHO, 23),
    (libc::PENDIN, 29),
    (libc::NOFLSH, 31),
];
const CONTROL_CHARS: [(usize, usize); 16] = [
    (libc::VEOF, 0),
    (libc::VEOL, 1),
    (libc::VEOL2, 2),
    (libc::VERASE, 3),
    (libc::VWERASE, 4),
    (libc::VKILL, 5),
    (libc::VREPRINT, 6),
    (libc::VINTR, 8),
    (libc::VQUIT, 9),
    (libc::VSUSP, 10),
    (libc::VSTART, 12),
    (libc::VSTOP, 13),
    (libc::VLNEXT, 14),
    (libc::VDISCARD, 15),
    (libc::VMIN, 16),
    (libc::VTIME, 17),
];

fn speed(rate: u32) -> u32 {
    match rate {
        0..=15 => [
            0, 50, 75, 110, 134, 150, 200, 300, 600, 1200, 1800, 2400, 4800, 9600, 19200, 38400,
        ][rate as usize],
        4097..=4111 => [
            57600, 115200, 230400, 460800, 500000, 576000, 921600, 1000000, 1152000, 1500000,
            2000000, 2500000, 3000000, 3500000, 4000000,
        ][rate as usize - 4097],
        _ => 0,
    }
}

fn get_termios(fd: u64, address: u64) -> SyscallResult {
    let mut settings = std::mem::MaybeUninit::<libc::termios>::uninit();

    if unsafe { libc::tcgetattr(fd as i32, settings.as_mut_ptr()) } == -1 {
        return Err(errno::translate(nix::errno::Errno::last_raw()));
    }

    let settings = unsafe { settings.assume_init() };

    // FreeBSD amd64 stores four flag words, 20 control characters and two speeds.
    let mut output = [0u8; 44];
    let mut input = settings.c_iflag & 0x1ff;
    input |= (settings.c_iflag & libc::IXON) >> 1;
    input |= (settings.c_iflag & libc::IXOFF) >> 2;
    input |= (settings.c_iflag & libc::IXANY) << 1;
    input |= (settings.c_iflag & libc::IMAXBEL) >> 1;
    input |= (settings.c_iflag & libc::IUTF8) >> 1;

    let mut control = (settings.c_cflag & 0xff0) << 4;
    control |= (settings.c_cflag & libc::CRTSCTS) >> 15;
    control |= (settings.c_cflag & libc::CRTSCTS) >> 14;

    let mut local = 0;
    for (flag, bit) in LOCAL_FLAGS {
        if settings.c_lflag & flag != 0 {
            local |= 1u32 << bit;
        }
    }

    for (offset, value) in [
        (0, input),
        (
            4,
            (settings.c_oflag & libc::OPOST) | ((settings.c_oflag & libc::ONLCR) >> 1),
        ),
        (8, control),
        (12, local),
        (36, speed(unsafe { libc::cfgetispeed(&settings) })),
        (40, speed(unsafe { libc::cfgetospeed(&settings) })),
    ] {
        output[offset..offset + 4].copy_from_slice(&value.to_ne_bytes());
    }

    output[16..36].fill(0xff);
    for (source, target) in CONTROL_CHARS {
        let value = settings.c_cc[source];
        if value != 0 || target >= 16 {
            output[16 + target] = value;
        }
    }

    copy(address, &mut output, true)
}

fn set_termios(fd: u64, address: u64, action: i32) -> SyscallResult {
    let mut input = [0u8; 44];
    copy(address, &mut input, false)?;

    let word = |offset: usize| {
        let mut bytes = [0; 4];
        bytes.copy_from_slice(&input[offset..offset + 4]);
        u32::from_ne_bytes(bytes)
    };

    let mut settings = std::mem::MaybeUninit::<libc::termios>::uninit();
    if unsafe { libc::tcgetattr(fd as i32, settings.as_mut_ptr()) } == -1 {
        return Err(errno::translate(nix::errno::Errno::last_raw()));
    }

    let mut settings = unsafe { settings.assume_init() };
    let flags = word(0);
    settings.c_iflag = (flags & 0x1ff)
        | ((flags << 1) & (libc::IXON | libc::IMAXBEL | libc::IUTF8))
        | ((flags << 2) & libc::IXOFF)
        | ((flags >> 1) & libc::IXANY);
    settings.c_oflag = (word(4) & libc::OPOST) | ((word(4) << 1) & libc::ONLCR);
    settings.c_cflag = (settings.c_cflag & !(0xff0 | libc::CRTSCTS)) | ((word(8) >> 4) & 0xff0);
    if word(8) & 0x30000 != 0 {
        settings.c_cflag |= libc::CRTSCTS;
    }

    for (flag, bit) in LOCAL_FLAGS {
        settings.c_lflag &= !flag;
        if word(12) & (1 << bit) != 0 {
            settings.c_lflag |= flag;
        }
    }

    for (target, source) in CONTROL_CHARS {
        let value = input[16 + source];
        settings.c_cc[target] = if value == 0xff && source < 16 {
            0
        } else {
            value
        };
    }

    let rate = |baud| {
        (0..=15)
            .chain(4097..=4111)
            .find(|&rate| speed(rate) == baud)
            .ok_or(errno::EINVAL)
    };
    let output = rate(word(40))?;
    let input = rate(word(36))?;
    if unsafe { libc::cfsetospeed(&mut settings, output) } == -1
        || unsafe { libc::cfsetispeed(&mut settings, input) } == -1
        || unsafe { libc::tcsetattr(fd as i32, action, &settings) } == -1
    {
        return Err(errno::translate(nix::errno::Errno::last_raw()));
    }

    Ok(crate::syscall::SyscallReturn { rax: 0, rdx: None })
}
