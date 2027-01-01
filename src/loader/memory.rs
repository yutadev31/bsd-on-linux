use std::{ffi::c_void, num::NonZeroUsize, ptr::NonNull};

use anyhow::{Context, ensure};
use elf::abi::{PF_R, PF_W, PF_X};
use nix::sys::mman::{MapFlags, ProtFlags, mmap_anonymous, mprotect, munmap};

use crate::loader::layout::SegmentLayout;

pub struct MappedRegion {
    addr: NonNull<c_void>,
    len: usize,
}

impl Drop for MappedRegion {
    fn drop(&mut self) {
        unsafe {
            let _ = munmap(self.addr, self.len);
        }
    }
}

pub fn map_segments(layouts: &[SegmentLayout]) -> anyhow::Result<Vec<MappedRegion>> {
    layouts.iter().map(map_segment).collect()
}

fn map_segment(layout: &SegmentLayout) -> anyhow::Result<MappedRegion> {
    let addr = NonZeroUsize::new(usize::try_from(layout.page_start)?)
        .context("Invalid mapping address")?;

    let len = NonZeroUsize::new(usize::try_from(layout.mapping_size())?)
        .context("Invalid mapping size")?;

    let ptr = unsafe {
        mmap_anonymous(
            Some(addr),
            len,
            ProtFlags::PROT_READ | ProtFlags::PROT_WRITE,
            MapFlags::MAP_PRIVATE | MapFlags::MAP_ANONYMOUS | MapFlags::MAP_FIXED_NOREPLACE,
        )?
    };

    let region = MappedRegion {
        addr: ptr,
        len: len.get(),
    };

    ensure!(
        ptr.as_ptr() as usize == addr.get(),
        "Unexpected mapping address"
    );

    Ok(region)
}

pub fn copy_segment_data<'a>(
    data: impl IntoIterator<Item = &'a [u8]>,
    layouts: &[SegmentLayout],
    regions: &mut [MappedRegion],
) -> anyhow::Result<()> {
    ensure!(layouts.len() == regions.len(), "Segment count mismatch");

    for ((data, layout), region) in data.into_iter().zip(layouts.iter()).zip(regions.iter_mut()) {
        copy_segment(data, layout, region)?;
    }

    Ok(())
}

fn copy_segment(
    data: &[u8],
    layout: &SegmentLayout,
    region: &mut MappedRegion,
) -> anyhow::Result<()> {
    let filesz = usize::try_from(layout.filesz)?;
    let page_offset = usize::try_from(layout.vaddr - layout.page_start)?;

    ensure!(
        page_offset <= region.len && filesz <= region.len - page_offset,
        "Segment exceeds mapped region"
    );

    unsafe {
        std::ptr::copy_nonoverlapping(
            data.as_ptr(),
            region.addr.as_ptr().cast::<u8>().add(page_offset),
            filesz,
        );
    }

    Ok(())
}

fn to_prot_flags(flags: u32) -> ProtFlags {
    let mut prot = ProtFlags::empty();

    if flags & PF_R != 0 {
        prot |= ProtFlags::PROT_READ;
    }

    if flags & PF_W != 0 {
        prot |= ProtFlags::PROT_WRITE;
    }

    if flags & PF_X != 0 {
        prot |= ProtFlags::PROT_EXEC;
    }

    prot
}

pub fn protect_segments(layouts: &[SegmentLayout], regions: &[MappedRegion]) -> anyhow::Result<()> {
    for (layout, region) in layouts.iter().zip(regions.iter()) {
        protect_segment(layout, region)?;
    }

    Ok(())
}

fn protect_segment(layout: &SegmentLayout, region: &MappedRegion) -> anyhow::Result<()> {
    unsafe {
        mprotect(region.addr, region.len, to_prot_flags(layout.flags))?;
    }

    Ok(())
}
