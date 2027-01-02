use nix::libc;

use super::{SyscallResult, errno};

// Let the kernel validate guest pointers before reading or writing them.
pub(super) fn copy(address: u64, bytes: &mut [u8], write: bool) -> SyscallResult {
    let local = libc::iovec {
        iov_base: bytes.as_mut_ptr().cast(),
        iov_len: bytes.len(),
    };
    let remote = libc::iovec {
        iov_base: address as *mut libc::c_void,
        iov_len: bytes.len(),
    };

    let count = unsafe {
        let pid = libc::getpid();

        if write {
            libc::process_vm_writev(pid, &local, 1, &remote, 1, 0)
        } else {
            libc::process_vm_readv(pid, &local, 1, &remote, 1, 0)
        }
    };

    if count == -1 {
        return Err(errno::translate(nix::errno::Errno::last_raw()));
    }

    if count != bytes.len() as isize {
        return Err(errno::translate(libc::EFAULT));
    }

    errno::from_linux(0)
}
