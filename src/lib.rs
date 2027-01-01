use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

use anyhow::anyhow;
use nix::unistd::{SysconfVar, sysconf};
use rustix::thread::SysCallUserDispatchFastSwitch;

use crate::{
    elf::Elf,
    loader::{
        entry::enter_elf,
        layout::plan_segment_layouts,
        memory::{copy_segment_data, map_segments, protect_segments},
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
    let size = sysconf(SysconfVar::PAGE_SIZE)?
        .filter(|size| *size > 0)
        .ok_or_else(|| anyhow!("Failed to get page size"))?;

    PAGE_SIZE.store(size as u64, Ordering::Relaxed);

    let mut args = args;

    let file_data = fs::read(&args[0])?;
    let elf = Elf::parse(&file_data)?;

    let segments = elf.load_segments();

    let layouts = plan_segment_layouts(segments.iter().map(|segment| &segment.header))?;

    let (mut mapped_regions, bias) = map_segments(&layouts, elf.is_dynamic())?;

    copy_segment_data(
        segments.iter().map(|segment| segment.data),
        &layouts,
        &mut mapped_regions,
    )?;

    protect_segments(&layouts, &mapped_regions)?;

    let auxv = elf.build_auxv(bias)?;

    let stack = Stack::allocate(STACK_SIZE)?;

    args[0] = Path::new(&args[0])
        .canonicalize()?
        .to_string_lossy()
        .into_owned();

    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
    let envs = [
        "PATH=/bin:/usr/bin:/rescue",
        "HOME=/root",
        "USER=root",
        "TERM=xterm-256color",
        "LANG=C",
    ];

    let stack_pointer = unsafe { build_initial_stack(&stack, &args, &envs, &auxv)? };

    let entry = elf.entry_point(bias);

    init_syscall_dispatch()?;

    SELECTOR.store(
        SysCallUserDispatchFastSwitch::Block as u8,
        Ordering::Relaxed,
    );

    unsafe {
        enter_elf(entry as usize, stack_pointer);
    }
}
