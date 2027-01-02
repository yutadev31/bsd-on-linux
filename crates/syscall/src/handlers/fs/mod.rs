pub mod dir;
pub mod fd;
pub mod io;
pub mod ioctl;
pub mod path;
pub mod stat;

fn write_bytes(buffer: &mut [u8], offset: usize, bytes: &[u8]) {
    buffer[offset..offset + bytes.len()].copy_from_slice(bytes);
}
