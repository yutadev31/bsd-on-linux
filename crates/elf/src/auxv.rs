use elf::{ElfBytes, endian::LittleEndian};

const AT_NULL: u64 = 0;
const AT_PHDR: u64 = 3;
const AT_PHENT: u64 = 4;
const AT_PHNUM: u64 = 5;
const AT_PAGESZ: u64 = 6;
const AT_BASE: u64 = 7;
const AT_FLAGS: u64 = 8;
const AT_ENTRY: u64 = 9;
const AT_EHDRFLAGS: u64 = 24;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AuxEntry {
    pub a_type: u64,
    pub a_val: u64,
}

impl AuxEntry {
    pub const fn new(a_type: u64, a_val: u64) -> Self {
        Self { a_type, a_val }
    }
}

pub fn build_auxv(
    elf: &ElfBytes<'_, LittleEndian>,
    phdr_addr: u64,
    entry: u64,
    base: u64,
    page_size: u64,
) -> Vec<AuxEntry> {
    vec![
        AuxEntry::new(AT_PHDR, phdr_addr),
        AuxEntry::new(AT_PHENT, elf.ehdr.e_phentsize as u64),
        AuxEntry::new(AT_PHNUM, elf.ehdr.e_phnum as u64),
        AuxEntry::new(AT_PAGESZ, page_size),
        AuxEntry::new(AT_BASE, base),
        AuxEntry::new(AT_FLAGS, 0),
        AuxEntry::new(AT_ENTRY, entry),
        AuxEntry::new(AT_EHDRFLAGS, elf.ehdr.e_flags as u64),
        AuxEntry::new(AT_NULL, 0),
    ]
}
