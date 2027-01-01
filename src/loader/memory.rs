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

pub fn map_segments(
    layouts: &[SegmentLayout],
    dynamic: bool,
) -> anyhow::Result<(Vec<MappedRegion>, u64)> {
    if !dynamic {
        return Ok((
            layouts
                .iter()
                .map(map_segment)
                .collect::<anyhow::Result<_>>()?,
            0,
        ));
    }

    let start = layouts
        .iter()
        .map(|layout| layout.page_start)
        .min()
        .context("Missing PT_LOAD")?;
    let end = layouts
        .iter()
        .map(|layout| layout.page_end)
        .max()
        .context("Missing PT_LOAD")?;
    let len = NonZeroUsize::new(usize::try_from(end - start)?).context("Empty image")?;

    let addr = unsafe {
        mmap_anonymous(
            None,
            len,
            ProtFlags::PROT_NONE,
            MapFlags::MAP_PRIVATE | MapFlags::MAP_ANONYMOUS,
        )?
    };

    let region = MappedRegion {
        addr,
        len: len.get(),
    };
    let bias = (addr.as_ptr() as u64)
        .checked_sub(start)
        .context("Invalid load bias")?;

    for layout in layouts {
        let ptr = unsafe { addr.byte_add((layout.page_start - start) as usize) };
        unsafe {
            mprotect(
                ptr,
                layout.mapping_size() as usize,
                ProtFlags::PROT_READ | ProtFlags::PROT_WRITE,
            )?;
        }
    }

    Ok((vec![region], bias))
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
    let start = layouts
        .iter()
        .map(|layout| layout.page_start)
        .min()
        .context("Missing PT_LOAD")?;

    for (index, (data, layout)) in data.into_iter().zip(layouts).enumerate() {
        let shared = regions.len() == 1;
        let region = &mut regions[if shared { 0 } else { index }];
        let base = if shared { start } else { layout.page_start };

        copy_segment(data, layout, region, base)?;
    }

    Ok(())
}

fn copy_segment(
    data: &[u8],
    layout: &SegmentLayout,
    region: &mut MappedRegion,
    base: u64,
) -> anyhow::Result<()> {
    let filesz = usize::try_from(layout.filesz)?;
    let page_offset = usize::try_from(layout.vaddr - base)?;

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
    let start = layouts
        .iter()
        .map(|layout| layout.page_start)
        .min()
        .context("Missing PT_LOAD")?;

    for (index, layout) in layouts.iter().enumerate() {
        let ptr = if regions.len() == 1 {
            unsafe {
                regions[0]
                    .addr
                    .byte_add((layout.page_start - start) as usize)
            }
        } else {
            regions[index].addr
        };

        unsafe {
            mprotect(
                ptr,
                layout.mapping_size() as usize,
                to_prot_flags(layout.flags),
            )?;
        }
    }

    Ok(())
}
