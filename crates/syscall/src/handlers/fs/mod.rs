mod dir;
mod fd;
mod io;
mod ioctl;
mod path;
mod stat;

pub use dir::{chdir, fchdir, getcwd, getdirentries};
pub use fd::{close, dup, dup2, fcntl, open, openat, pipe2};
pub use io::{
    copy_file_range, ftruncate, lseek, pread, preadv, pwrite, pwritev, read, readv, write, writev,
};
pub use ioctl::ioctl;
pub use path::{
    access, link, linkat, lpathconf, mkdir, pathconf, readlink, rename, renameat, rmdir, symlink,
    symlinkat, unlink, unlinkat,
};
pub use stat::{chmod, chown, fchmod, fchmodat, fchown, fchownat, fstat, fstatat, lchmod, lchown};

fn write_bytes(buffer: &mut [u8], offset: usize, bytes: &[u8]) {
    buffer[offset..offset + bytes.len()].copy_from_slice(bytes);
}
