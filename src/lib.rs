use std::{fs, path::Path};

use anyhow::anyhow;
use nix::unistd::{SysconfVar, sysconf};

use crate::{
    elf::Elf,
    loader::{
        layout::plan_segment_layouts,
        memory::{copy_segment_data, map_segments, protect_segments},
        stack::{STACK_SIZE, Stack, build_initial_stack},
    },
};

mod elf;
mod loader;

pub fn execute_elf(path: &Path) -> anyhow::Result<()> {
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
    let args = ["/rescue/echo", "Hello", "World"];
    let envs = [
        "PATH=/bin:/usr/bin:/rescue",
        "HOME=/root",
        "USER=root",
        "TERM=xterm-256color",
        "LANG=C",
    ];

    unsafe { build_initial_stack(&stack, &args, &envs, &auxv)? };

    Ok(())
}
