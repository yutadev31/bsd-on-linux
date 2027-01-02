use nix::libc;

use crate::{SyscallResult, SyscallReturn};

pub const EIO: i32 = 5;
pub const ENOEXEC: i32 = 8;
pub const EINVAL: i32 = 22;
pub const EMLINK: i32 = 31;
pub const EOPNOTSUPP: i32 = 45;
pub const ELOOP: i32 = 62;
pub const ENOSYS: i32 = 78;

pub fn from_linux(ret: u64) -> SyscallResult {
    if !(-4095..=-1).contains(&(ret as i64)) {
        return Ok(SyscallReturn {
            rax: ret,
            rdx: None,
        });
    }

    Err(translate(-(ret as i32)))
}

pub fn translate(errno: i32) -> i32 {
    match errno {
        1..=10 | 12..=34 => errno,
        libc::EDEADLK => 11,
        libc::EAGAIN => 35,
        libc::EINPROGRESS => 36,
        libc::EALREADY => 37,
        libc::ENOTSOCK => 38,
        libc::EDESTADDRREQ => 39,
        libc::EMSGSIZE => 40,
        libc::EPROTOTYPE => 41,
        libc::ENOPROTOOPT => 42,
        libc::EPROTONOSUPPORT => 43,
        libc::ESOCKTNOSUPPORT => 44,
        libc::EOPNOTSUPP => EOPNOTSUPP,
        libc::EPFNOSUPPORT => 46,
        libc::EAFNOSUPPORT => 47,
        libc::EADDRINUSE => 48,
        libc::EADDRNOTAVAIL => 49,
        libc::ENETDOWN => 50,
        libc::ENETUNREACH => 51,
        libc::ENETRESET => 52,
        libc::ECONNABORTED => 53,
        libc::ECONNRESET => 54,
        libc::ENOBUFS => 55,
        libc::EISCONN => 56,
        libc::ENOTCONN => 57,
        libc::ESHUTDOWN => 58,
        libc::ETOOMANYREFS => 59,
        libc::ETIMEDOUT => 60,
        libc::ECONNREFUSED => 61,
        libc::ELOOP => ELOOP,
        libc::ENAMETOOLONG => 63,
        libc::EHOSTDOWN => 64,
        libc::EHOSTUNREACH => 65,
        libc::ENOTEMPTY => 66,
        libc::EUSERS => 68,
        libc::EDQUOT => 69,
        libc::ESTALE => 70,
        libc::EREMOTE => 71,
        libc::ENOLCK => 77,
        libc::ENOSYS => ENOSYS,
        libc::EIDRM => 82,
        libc::ENOMSG => 83,
        libc::EOVERFLOW => 84,
        libc::ECANCELED => 85,
        libc::EILSEQ => 86,
        libc::ENODATA => 87,
        libc::EBADMSG => 89,
        libc::EMULTIHOP => 90,
        libc::ENOLINK => 91,
        libc::EPROTO => 92,
        libc::ENOTRECOVERABLE => 95,
        libc::EOWNERDEAD => 96,
        _ => EIO,
    }
}
