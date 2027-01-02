mod entry;
mod layout;
mod memory;
mod stack;

use anyhow::{Context, ensure};
use bsdonlinux_elf::Elf;
use layout::plan_segment_layouts;
use memory::{MappedRegion, copy_segment_data, map_segments, protect_segments};
use stack::{STACK_SIZE, Stack, build_initial_stack};
use std::{fs, path::Path};

pub struct LoadedProgram {
    _program: Vec<MappedRegion>,
    _interpreter: Option<Vec<MappedRegion>>,
    stack: Stack,
    entry: usize,
    stack_pointer: usize,
}

impl LoadedProgram {
    pub fn stack_bounds(&self) -> (usize, usize) {
        (self.stack.top(), self.stack.size())
    }

    /// # Safety
    /// The caller must initialize syscall dispatch before transferring control.
    pub unsafe fn enter(self) -> ! {
        unsafe { entry::enter_elf(self.entry, self.stack_pointer) }
    }
}

pub fn load(
    path: &Path,
    args: &[&[u8]],
    mut envs: Vec<&[u8]>,
    defaults: bool,
    page_size: u64,
) -> anyhow::Result<LoadedProgram> {
    ensure!(page_size.is_power_of_two(), "Invalid page size");
    let file_data = fs::read(path)?;
    let elf = Elf::parse(&file_data)?;

    let (_program, bias) = load_image(&elf, page_size)?;
    let (mut entry, mut base) = (elf.entry_point(bias)?, 0);

    let _interpreter = if let Some(path) = elf.interpreter() {
        let path = Path::new("sysroot").join(path.strip_prefix("/")?);
        let bytes =
            fs::read(&path).with_context(|| format!("Failed to read {}", path.display()))?;
        let linker = Elf::parse(&bytes)?;
        ensure!(
            linker.is_dynamic() && linker.interpreter().is_none(),
            "Invalid ELF interpreter"
        );

        let (regions, linker_bias) = load_image(&linker, page_size)?;
        base = linker_bias;
        entry = linker.entry_point(base)?;

        Some(regions)
    } else {
        None
    };

    let auxv = elf.build_auxv(bias, base, page_size)?;

    let stack = Stack::allocate(STACK_SIZE, page_size)?;

    if defaults && elf.interpreter().is_some() {
        envs.push(b"LD_LIBRARY_PATH=sysroot/lib:sysroot/usr/lib");
    }

    let stack_pointer = unsafe { build_initial_stack(&stack, args, &envs, &auxv)? };

    Ok(LoadedProgram {
        _program,
        _interpreter,
        stack,
        entry: entry as usize,
        stack_pointer,
    })
}

fn load_image(elf: &Elf<'_>, page_size: u64) -> anyhow::Result<(Vec<MappedRegion>, u64)> {
    let segments = elf.load_segments();

    let layouts = plan_segment_layouts(segments.iter().map(|segment| &segment.header), page_size)?;

    let (mapped_regions, bias) = map_segments(&layouts, elf.is_dynamic(), page_size)?;

    copy_segment_data(
        segments.iter().map(|segment| segment.data),
        &layouts,
        &mapped_regions,
        bias,
    )?;

    protect_segments(&layouts, &mapped_regions, bias)?;

    Ok((mapped_regions, bias))
}
