#![forbid(unsafe_code)]

use anyhow::Context;
use elf::{ElfBytes, endian::LittleEndian};

use crate::{
    auxv::build_auxv,
    header::validate_elf_header,
    segment::{ElfSegments, parse_segments},
};

mod auxv;
mod header;
mod segment;

pub use auxv::AuxEntry;
pub use segment::LoadSegment;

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

    pub fn is_dynamic(&self) -> bool {
        self.inner.ehdr.e_type == elf::abi::ET_DYN
    }

    pub fn interpreter(&self) -> Option<&std::path::Path> {
        self.segments.interpreter
    }

    pub fn build_auxv(
        &self,
        bias: u64,
        base: u64,
        page_size: u64,
    ) -> anyhow::Result<Vec<auxv::AuxEntry>> {
        let phdr_addr = match self.segments.phdr {
            Some(phdr) => phdr.p_vaddr,
            None => {
                let header = &self.inner.ehdr;
                let size = u64::from(header.e_phnum) * u64::from(header.e_phentsize);

                self.segments
                    .loads
                    .iter()
                    .find_map(|load| {
                        let segment = &load.header;
                        let offset = header.e_phoff.checked_sub(segment.p_offset)?;
                        let remaining = segment.p_filesz.checked_sub(offset)?;

                        if size > remaining {
                            return None;
                        }

                        segment.p_vaddr.checked_add(offset)
                    })
                    .context("Program header table is not mapped by a PT_LOAD segment")?
            }
        };

        let phdr_addr = phdr_addr.checked_add(bias).context("AT_PHDR overflow")?;
        let auxv = build_auxv(
            &self.inner,
            phdr_addr,
            self.entry_point(bias)?,
            base,
            page_size,
        );

        Ok(auxv)
    }

    pub fn entry_point(&self, bias: u64) -> anyhow::Result<u64> {
        self.inner
            .ehdr
            .e_entry
            .checked_add(bias)
            .context("Entry point overflow")
    }

    pub fn load_segments(&self) -> &[LoadSegment<'a>] {
        &self.segments.loads
    }
}
