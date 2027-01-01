use anyhow::anyhow;
use elf::{ElfBytes, endian::LittleEndian};

use crate::elf::{
    auxv::build_auxv,
    header::validate_elf_header,
    segment::{ElfSegments, LoadSegment, parse_segments},
};

mod auxv;
mod header;
mod segment;

pub use auxv::AuxEntry;

pub struct Elf<'a> {
    inner: ElfBytes<'a, LittleEndian>,
    segments: ElfSegments<'a>,
}

impl<'a> Elf<'a> {
    pub fn parse(bytes: &'a [u8]) -> anyhow::Result<Self> {
        let inner = ElfBytes::<LittleEndian>::minimal_parse(bytes)?;
        validate_elf_header(&inner)?;

        let segments = parse_segments(&inner)?;

        Ok(Self { inner, segments })
    }

    pub fn build_auxv(&self, page_size: u64) -> anyhow::Result<Vec<auxv::AuxEntry>> {
        let phdr = self
            .segments
            .phdr
            .ok_or_else(|| anyhow!("Missing PT_PHDR segment"))?;

        let auxv = build_auxv(&self.inner, phdr.p_vaddr, page_size);

        Ok(auxv)
    }

    pub fn entry_point(&self) -> u64 {
        self.inner.ehdr.e_entry
    }

    pub fn load_segments(&self) -> &[LoadSegment<'a>] {
        &self.segments.loads
    }
}
