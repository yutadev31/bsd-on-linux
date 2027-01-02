use nix::libc;

pub fn to_linux(flags: u64, protection: u64, page: u64) -> Result<(u64, u64), i32> {
    let shift = flags >> 24;

    if flags & !0xff063013 != 0 || shift >= 63 {
        return Err(libc::EINVAL);
    }

    // MAP_GUARD reserves an inaccessible range for later MAP_FIXED mappings.
    if flags & 0x2000 != 0 && (protection != 0 || flags & 0x1003 != 0) {
        return Err(libc::EINVAL);
    }

    let sharing = match flags & 3 {
        1 => libc::MAP_SHARED,
        2 => libc::MAP_PRIVATE,
        0 if protection == 0 => libc::MAP_PRIVATE,
        _ => return Err(libc::EINVAL),
    };

    // MAP_NOCORE and MAP_PREFAULT_READ are advisory hints.
    let mut translated = sharing as u64;

    if flags & 0x3000 != 0 {
        translated |= libc::MAP_ANONYMOUS as u64;
    }

    if flags & 0x10 != 0 {
        translated |= libc::MAP_FIXED as u64;
    }

    let alignment = 1u64 << shift;

    if alignment > page && (flags & 0x10 != 0 || flags & 0x3000 == 0) {
        return Err(libc::EINVAL);
    }

    Ok((translated, alignment))
}
