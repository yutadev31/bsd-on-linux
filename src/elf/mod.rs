use anyhow::anyhow;
use elf::{ElfBytes, endian::LittleEndian, segment::ProgramHeader};

use crate::elf::{
    auxv::build_auxv,
    header::validate_elf_header,
    segment::{LoadSegment, parse_load_segments, parse_phdr_segment},
};

pub mod auxv;
mod header;
pub mod segment;

pub struct Elf<'a> {
    inner: ElfBytes<'a, LittleEndian>,
    phdr_segment: Option<ProgramHeader>,
    load_segments: Vec<LoadSegment<'a>>,
}

impl<'a> Elf<'a> {
    pub fn parse(bytes: &'a [u8]) -> anyhow::Result<Self> {
        let inner = ElfBytes::<LittleEndian>::minimal_parse(bytes)?;

        validate_elf_header(&inner)?;
        let phdr_segment = parse_phdr_segment(&inner)?;
        let load_segments = parse_load_segments(&inner)?;

        Ok(Self {
            inner,
            phdr_segment,
            load_segments,
        })
    }

    pub fn build_auxv(&self, page_size: u64) -> anyhow::Result<Vec<auxv::AuxEntry>> {
        let phdr = self
            .phdr_segment
            .ok_or_else(|| anyhow!("Missing PT_PHDR segment"))?;
        let auxv = build_auxv(&self.inner, phdr.p_vaddr, page_size);

        Ok(auxv)
    }

    pub fn entry_point(&self) -> u64 {
        self.inner.ehdr.e_entry
    }

    pub fn load_segments(&self) -> &[LoadSegment<'a>] {
        &self.load_segments
    }
}
