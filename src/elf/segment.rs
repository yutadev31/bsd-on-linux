use anyhow::Context;
use elf::{
    ElfBytes,
    abi::{PT_LOAD, PT_PHDR},
    endian::LittleEndian,
    segment::ProgramHeader,
};

pub struct ElfSegments<'a> {
    pub phdr: Option<ProgramHeader>,
    pub loads: Vec<LoadSegment<'a>>,
}

pub struct LoadSegment<'a> {
    pub header: ProgramHeader,
    pub data: &'a [u8],
}

pub fn parse_segments<'a>(elf: &ElfBytes<'a, LittleEndian>) -> anyhow::Result<ElfSegments<'a>> {
    let segments = elf.segments().context("Missing program header table")?;

    let mut phdr = None;
    let mut loads = Vec::new();

    for header in segments.iter() {
        match header.p_type {
            PT_PHDR => {
                phdr = Some(header);
            }
            PT_LOAD => {
                loads.push(LoadSegment {
                    header,
                    data: elf.segment_data(&header)?,
                });
            }
            _ => {}
        }
    }

    Ok(ElfSegments { phdr, loads })
}
