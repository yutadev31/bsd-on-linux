use elf::segment::ProgramHeader;

fn align_down(value: u64, align: u64) -> u64 {
    value & !(align - 1)
}

pub struct SegmentLayout {
    pub page_start: u64,
    pub page_end: u64,

    pub vaddr: u64,
    pub offset: u64,

    pub filesz: u64,
    pub memsz: u64,

    pub align: u64,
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
    let page_size = crate::page_size();

    let layouts = program_headers
        .into_iter()
        .map(|ph| {
            anyhow::ensure!(
                ph.p_align <= 1 || ph.p_align.is_power_of_two(),
                "Invalid PT_LOAD alignment"
            );

            let end = ph
                .p_vaddr
                .checked_add(ph.p_memsz)
                .and_then(|end| end.checked_add(page_size - 1))
                .ok_or_else(|| anyhow::anyhow!("PT_LOAD address overflow"))?;

            Ok(SegmentLayout {
                page_start: align_down(ph.p_vaddr, page_size),
                page_end: align_down(end, page_size),

                vaddr: ph.p_vaddr,
                offset: ph.p_offset,

                filesz: ph.p_filesz,
                memsz: ph.p_memsz,

                align: ph.p_align.max(page_size),
                flags: ph.p_flags,
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;

    Ok(layouts)
}
