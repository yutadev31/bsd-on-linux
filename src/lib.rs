use std::{
    ffi::OsStr,
    fs,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

use anyhow::{Context, anyhow, ensure};
use nix::unistd::{SysconfVar, sysconf};
use rustix::thread::SysCallUserDispatchFastSwitch;

use crate::{
    elf::Elf,
    loader::{
        entry::enter_elf,
        layout::plan_segment_layouts,
        memory::{MappedRegion, copy_segment_data, map_segments, protect_segments},
        stack::{STACK_SIZE, Stack, build_initial_stack},
    },
    syscall::handler::{SELECTOR, init_syscall_dispatch},
};

mod elf;
mod flags;
mod loader;
mod syscall;

static PAGE_SIZE: AtomicU64 = AtomicU64::new(0);

fn page_size() -> u64 {
    PAGE_SIZE.load(Ordering::Relaxed)
}

pub fn execute_elf(args: Vec<String>) -> anyhow::Result<()> {
    let path = Path::new(&args[0]).canonicalize()?;
    let mut args = args;
    args[0] = path.to_string_lossy().into_owned();

    let args = args.iter().map(|arg| arg.as_bytes()).collect::<Vec<_>>();
    let envs = vec![
        b"PATH=/bin:/usr/bin:/rescue".as_slice(),
        b"HOME=/root",
        b"USER=root",
        b"TERM=xterm-256color",
        b"LANG=C",
    ];

    run(&path, &args, envs, true)
}

#[doc(hidden)]
pub fn reexecute(path: &OsStr, args: &[std::ffi::OsString]) -> anyhow::Result<()> {
    unsafe extern "C" {
        static environ: *const *const std::ffi::c_char;
    }

    let mut envs = Vec::new();
    unsafe {
        let mut cursor = environ;
        while !(*cursor).is_null() {
            envs.push(std::ffi::CStr::from_ptr(*cursor).to_bytes());
            cursor = cursor.add(1);
        }
    }

    let args = args
        .iter()
        .map(|arg| arg.as_encoded_bytes())
        .collect::<Vec<_>>();
    run(Path::new(path), &args, envs, false)
}

fn run(path: &Path, args: &[&[u8]], mut envs: Vec<&[u8]>, defaults: bool) -> anyhow::Result<()> {
    let size = sysconf(SysconfVar::PAGE_SIZE)?
        .filter(|size| *size > 0)
        .ok_or_else(|| anyhow!("Failed to get page size"))?;

    PAGE_SIZE.store(size as u64, Ordering::Relaxed);

    let file_data = fs::read(path)?;
    let elf = Elf::parse(&file_data)?;

    let (_program, bias) = load_image(&elf)?;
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

        let (regions, linker_bias) = load_image(&linker)?;
        base = linker_bias;
        entry = linker.entry_point(base)?;

        Some(regions)
    } else {
        None
    };

    let auxv = elf.build_auxv(bias, base)?;

    let stack = Stack::allocate(STACK_SIZE)?;

    if defaults && elf.interpreter().is_some() {
        envs.push(b"LD_LIBRARY_PATH=sysroot/lib:sysroot/usr/lib");
    }

    let stack_pointer = unsafe { build_initial_stack(&stack, args, &envs, &auxv)? };

    init_syscall_dispatch()?;

    SELECTOR.store(
        SysCallUserDispatchFastSwitch::Block as u8,
        Ordering::Relaxed,
    );

    unsafe {
        enter_elf(entry as usize, stack_pointer);
    }
}

fn load_image(elf: &Elf<'_>) -> anyhow::Result<(Vec<MappedRegion>, u64)> {
    let segments = elf.load_segments();

    let layouts = plan_segment_layouts(segments.iter().map(|segment| &segment.header))?;

    let (mut mapped_regions, bias) = map_segments(&layouts, elf.is_dynamic())?;

    copy_segment_data(
        segments.iter().map(|segment| segment.data),
        &layouts,
        &mut mapped_regions,
    )?;

    protect_segments(&layouts, &mapped_regions)?;

    Ok((mapped_regions, bias))
}
