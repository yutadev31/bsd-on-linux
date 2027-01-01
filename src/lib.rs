use std::{fs, path::Path, sync::atomic::Ordering};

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
mod loader;
mod syscall;

pub fn execute_elf<P: AsRef<Path>>(path: P, args: Vec<String>) -> anyhow::Result<()> {
    let mut args = args;

    let file_data = fs::read(path)?;
    let elf = Elf::parse(&file_data)?;

    let segments = elf.load_segments();

    let layouts = plan_segment_layouts(segments.iter().map(|segment| &segment.header))?;

    let mut mapped_regions = map_segments(&layouts)?;

    copy_segment_data(
        segments.iter().map(|segment| segment.data),
        &layouts,
        &mut mapped_regions,
    )?;

    protect_segments(&layouts, &mapped_regions)?;

    let page_size =
        sysconf(SysconfVar::PAGE_SIZE)?.ok_or_else(|| anyhow!("Failed to get page size"))? as u64;

    let auxv = elf.build_auxv(page_size)?;

    let stack = Stack::allocate(STACK_SIZE)?;

    let path = Path::new(&args[0])
        .canonicalize()?
        .to_string_lossy()
        .to_string();

    args[0] = path;

    let args = args.iter().map(|s| s.as_str()).collect::<Vec<_>>();
    let envs = [
        "PATH=/bin:/usr/bin:/rescue",
        "HOME=/root",
        "USER=root",
        "TERM=xterm-256color",
        "LANG=C",
    ];

    let stack_pointer = unsafe { build_initial_stack(&stack, &args, &envs, &auxv)? };

    let entry = elf.entry_point();

    init_syscall_dispatch()?;

    SELECTOR.store(
        SysCallUserDispatchFastSwitch::Block as u8,
        Ordering::Relaxed,
    );

    unsafe {
        enter_elf(entry as usize, stack_pointer);
    }
}
