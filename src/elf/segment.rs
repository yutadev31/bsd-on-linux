use std::{ffi::CStr, os::unix::ffi::OsStrExt, path::Path};

use anyhow::{Context, ensure};
use elf::{
    ElfBytes,
    abi::{PT_INTERP, PT_LOAD, PT_PHDR},
    endian::LittleEndian,
    segment::ProgramHeader,
};

pub struct ElfSegments<'a> {
    pub interpreter: Option<&'a Path>,
    pub phdr: Option<ProgramHeader>,
    pub loads: Vec<LoadSegment<'a>>,
}

pub struct LoadSegment<'a> {
    pub header: ProgramHeader,
    pub data: &'a [u8],
}

pub fn parse_segments<'a>(elf: &ElfBytes<'a, LittleEndian>) -> anyhow::Result<ElfSegments<'a>> {
    let segments = elf.segments().context("Missing program header table")?;

    let mut interpreter = None;
    let mut phdr = None;
    let mut loads = Vec::new();

    for header in segments.iter() {
        match header.p_type {
            PT_PHDR => {
                phdr = Some(header);
            }
            PT_INTERP => {
                ensure!(interpreter.is_none(), "Duplicate PT_INTERP");
                let name = CStr::from_bytes_with_nul(elf.segment_data(&header)?)
                    .context("Invalid PT_INTERP")?;
                let path = Path::new(std::ffi::OsStr::from_bytes(name.to_bytes()));
                ensure!(
                    path.is_absolute()
                        && path.file_name().is_some()
                        && !path
                            .components()
                            .any(|part| part == std::path::Component::ParentDir),
                    "Invalid interpreter path"
                );
                interpreter = Some(path);
            }
            PT_LOAD => {
                anyhow::ensure!(header.p_filesz <= header.p_memsz, "Invalid PT_LOAD size");

                if header.p_memsz == 0 {
                    continue;
                }

                loads.push(LoadSegment {
                    header,
                    data: elf.segment_data(&header)?,
                });
            }
            _ => {}
        }
    }

    Ok(ElfSegments {
        interpreter,
        phdr,
        loads,
    })
}
