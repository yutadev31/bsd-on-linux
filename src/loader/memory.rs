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
        let mut ranges = layouts
            .iter()
            .map(|layout| (layout.page_start, layout.page_end))
            .collect::<Vec<_>>();
        ranges.sort_unstable();

        let mut merged: Vec<(u64, u64)> = Vec::new();
        for (start, end) in ranges {
            if let Some((_, previous_end)) = merged.last_mut()
                && start <= *previous_end
            {
                *previous_end = (*previous_end).max(end);
            } else {
                merged.push((start, end));
            }
        }

        let regions = merged
            .into_iter()
            .map(|(start, end)| map_fixed(start, end))
            .collect::<anyhow::Result<_>>()?;
        return Ok((regions, 0));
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

    let align = layouts
        .iter()
        .map(|layout| layout.align)
        .max()
        .context("Missing PT_LOAD")?;
    let extra = usize::try_from(align - crate::page_size())?;
    let reservation = len.checked_add(extra).context("Image size overflow")?;

    let addr = unsafe {
        mmap_anonymous(
            None,
            reservation,
            ProtFlags::PROT_NONE,
            MapFlags::MAP_PRIVATE | MapFlags::MAP_ANONYMOUS,
        )?
    };

    let mut region = MappedRegion {
        addr,
        len: reservation.get(),
    };
    let raw_bias = (addr.as_ptr() as u64)
        .checked_sub(start)
        .context("Invalid load bias")?;
    let padding = usize::try_from(raw_bias.wrapping_neg() & (align - 1))?;
    let bias = raw_bias
        .checked_add(padding as u64)
        .context("Invalid load bias")?;

    if padding > 0 {
        unsafe {
            munmap(region.addr, padding)?;
            region.addr = region.addr.byte_add(padding);
        }
        region.len -= padding;
    }

    if region.len > len.get() {
        unsafe {
            munmap(region.addr.byte_add(len.get()), region.len - len.get())?;
        }
        region.len = len.get();
    }

    let addr = region.addr;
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

fn map_fixed(start: u64, end: u64) -> anyhow::Result<MappedRegion> {
    let addr = NonZeroUsize::new(usize::try_from(start)?).context("Invalid mapping address")?;

    let len = NonZeroUsize::new(usize::try_from(end - start)?).context("Invalid mapping size")?;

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

fn region_for(regions: &[MappedRegion], address: u64) -> anyhow::Result<&MappedRegion> {
    let index = regions.partition_point(|region| region.addr.as_ptr() as u64 <= address);
    let region = index
        .checked_sub(1)
        .and_then(|index| regions.get(index))
        .context("Missing mapping")?;
    ensure!(
        address - (region.addr.as_ptr() as u64) < region.len as u64,
        "Missing mapping"
    );
    Ok(region)
}

pub fn copy_segment_data<'a>(
    data: impl IntoIterator<Item = &'a [u8]>,
    layouts: &[SegmentLayout],
    regions: &[MappedRegion],
    bias: u64,
) -> anyhow::Result<()> {
    for (data, layout) in data.into_iter().zip(layouts) {
        let address = layout
            .vaddr
            .checked_add(bias)
            .context("Segment address overflow")?;
        let region = region_for(regions, address)?;
        copy_segment(data, layout, region, region.addr.as_ptr() as u64 - bias)?;
    }

    Ok(())
}

fn copy_segment(
    data: &[u8],
    layout: &SegmentLayout,
    region: &MappedRegion,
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

pub fn protect_segments(
    layouts: &[SegmentLayout],
    regions: &[MappedRegion],
    bias: u64,
) -> anyhow::Result<()> {
    // Permissions are constant between consecutive segment boundaries.
    let mut boundaries = layouts
        .iter()
        .flat_map(|layout| [layout.page_start, layout.page_end])
        .collect::<Vec<_>>();
    boundaries.sort_unstable();
    boundaries.dedup();

    for range in boundaries.windows(2) {
        let start = range[0];
        let mut covering = layouts
            .iter()
            .filter(|layout| layout.page_start <= start && start < layout.page_end);
        let Some(first) = covering.next() else {
            continue;
        };

        let flags = covering.fold(first.flags, |flags, layout| flags | layout.flags);
        let address = start
            .checked_add(bias)
            .context("Segment address overflow")?;
        let region = region_for(regions, address)?;
        let ptr = unsafe {
            region
                .addr
                .byte_add(address as usize - region.addr.as_ptr() as usize)
        };

        unsafe {
            mprotect(ptr, (range[1] - start) as usize, to_prot_flags(flags))?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(start: u64, offset: u64, flags: u32) -> SegmentLayout {
        SegmentLayout {
            page_start: start,
            page_end: start + 4096,
            vaddr: start + offset,
            offset,
            filesz: 1,
            memsz: 1,
            align: 4096,
            flags,
        }
    }

    #[test]
    fn fixed_segments_share_page() -> anyhow::Result<()> {
        let layouts = [
            layout(0x200000000000, 0, PF_R),
            layout(0x200000000000, 128, PF_R),
        ];
        let (regions, bias) = map_segments(&layouts, false)?;
        assert_eq!(regions.len(), 1);
        copy_segment_data([&b"a"[..], &b"b"[..]], &layouts, &regions, bias)?;
        protect_segments(&layouts, &regions, bias)?;
        let bytes = regions[0].addr.as_ptr().cast::<u8>();
        assert_eq!(unsafe { (*bytes, *bytes.add(128)) }, (b'a', b'b'));
        Ok(())
    }

    #[test]
    fn shared_page_combines_permissions_only_on_overlap() -> anyhow::Result<()> {
        let mut layouts = [layout(0, 0, PF_R | PF_X), layout(4096, 128, PF_R | PF_W)];
        layouts[0].page_end = 8192;
        layouts[1].page_end = 12288;
        let (regions, bias) = map_segments(&layouts, true)?;
        protect_segments(&layouts, &regions, bias)?;

        let maps = std::fs::read_to_string("/proc/self/maps")?;
        for (offset, expected) in [(0, "r-xp"), (4096, "rwxp"), (8192, "rw-p")] {
            let prefix = format!("{:x}-", bias + offset);
            let mapping = maps
                .lines()
                .find(|line| line.starts_with(&prefix))
                .context("Missing page")?;
            assert_eq!(mapping.split_whitespace().nth(1), Some(expected));
        }
        Ok(())
    }

    #[test]
    fn dynamic_bias_respects_largest_alignment() -> anyhow::Result<()> {
        let mut layouts = [layout(4096, 0, PF_R), layout(8192, 0, PF_R)];
        layouts[1].align = 2 * 1024 * 1024;
        let (regions, bias) = map_segments(&layouts, true)?;
        assert_eq!(bias % layouts[1].align, 0);
        assert_eq!(regions[0].addr.as_ptr() as u64, bias + 4096);
        assert_eq!(regions[0].len, 8192);
        Ok(())
    }
}
