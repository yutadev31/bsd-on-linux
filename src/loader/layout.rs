use anyhow::anyhow;
use elf::segment::ProgramHeader;
use nix::unistd::{SysconfVar, sysconf};

fn align_down(value: u64, align: u64) -> u64 {
    value & !(align - 1)
}

fn align_up(value: u64, align: u64) -> u64 {
    (value + align - 1) & !(align - 1)
}

pub struct SegmentLayout {
    pub page_start: u64,
    pub page_end: u64,

    pub vaddr: u64,
    pub offset: u64,

    pub filesz: u64,
    pub memsz: u64,

    pub flags: u32,
}

impl SegmentLayout {
    pub fn mapping_size(&self) -> u64 {
        self.page_end - self.page_start
    }

    pub fn zero_size(&self) -> u64 {
        self.memsz - self.filesz
    }
}

pub fn plan_segment_layouts<'a>(
    program_headers: impl IntoIterator<Item = &'a ProgramHeader>,
) -> anyhow::Result<Vec<SegmentLayout>> {
    let page_size =
        sysconf(SysconfVar::PAGE_SIZE)?.ok_or_else(|| anyhow!("Failed to get page size"))? as u64;

    let layouts = program_headers
        .into_iter()
        .map(|ph| SegmentLayout {
            page_start: align_down(ph.p_vaddr, page_size),
            page_end: align_up(ph.p_vaddr + ph.p_memsz, page_size),

            vaddr: ph.p_vaddr,
            offset: ph.p_offset,

            filesz: ph.p_filesz,
            memsz: ph.p_memsz,

            flags: ph.p_flags,
        })
        .collect();

    Ok(layouts)
}
