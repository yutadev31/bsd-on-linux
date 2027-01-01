use anyhow::bail;
use elf::{
    ElfBytes,
    abi::{ELFOSABI_FREEBSD, EM_X86_64, ET_DYN, ET_EXEC},
    endian::LittleEndian,
    file::Class,
};

pub fn validate_elf_header(elf: &ElfBytes<'_, LittleEndian>) -> anyhow::Result<()> {
    if elf.ehdr.class != Class::ELF64 {
        bail!("Unsupported ELF class: expected ELF64");
    }

    if elf.ehdr.osabi != ELFOSABI_FREEBSD {
        bail!(
            "Unsupported OS ABI: expected FreeBSD, got {}",
            elf.ehdr.osabi
        );
    }

    if !matches!(elf.ehdr.e_type, ET_EXEC | ET_DYN) {
        bail!(
            "Unsupported ELF type: expected ET_EXEC or ET_DYN, got {}",
            elf.ehdr.e_type
        );
    }

    if elf.ehdr.e_machine != EM_X86_64 {
        bail!(
            "Unsupported architecture: expected x86_64, got {}",
            elf.ehdr.e_machine
        );
    }

    if elf.ehdr.e_phnum == 0 {
        bail!("ELF contains no program headers");
    }

    Ok(())
}
