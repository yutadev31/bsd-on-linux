use anyhow::Context;
use elf::{
    ElfBytes,
    abi::{PT_LOAD, PT_PHDR},
    endian::LittleEndian,
    segment::ProgramHeader,
};

pub struct LoadSegment<'a> {
    pub header: ProgramHeader,
    pub data: &'a [u8],
}

pub fn parse_phdr_segment<'a>(
    elf: &ElfBytes<'a, LittleEndian>,
) -> anyhow::Result<Option<ProgramHeader>> {
    let segments = elf.segments().context("Missing program header table")?;
    let header = segments.iter().find(|p| p.p_type == PT_PHDR);

    Ok(header)
}

pub fn parse_load_segments<'a>(
    elf: &ElfBytes<'a, LittleEndian>,
) -> anyhow::Result<Vec<LoadSegment<'a>>> {
    let segments = elf.segments().context("Missing program header table")?;

    segments
        .iter()
        .filter(|p| p.p_type == PT_LOAD)
        .map(|header| {
            Ok(LoadSegment {
                header,
                data: elf.segment_data(&header)?,
            })
        })
        .collect()
}
