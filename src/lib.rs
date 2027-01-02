use anyhow::anyhow;
use bsdonlinux_syscall::{block_dispatch, init_syscall_dispatch};
use nix::unistd::{SysconfVar, sysconf};
use std::{ffi::OsStr, path::Path};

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
        b"TERMPATH=sysroot/usr/share/misc/termcap",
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

fn run(path: &Path, args: &[&[u8]], envs: Vec<&[u8]>, defaults: bool) -> anyhow::Result<()> {
    let size = sysconf(SysconfVar::PAGE_SIZE)?
        .filter(|size| *size > 0)
        .ok_or_else(|| anyhow!("Failed to get page size"))?;

    let program = bsdonlinux_loader::load(path, args, envs, defaults, size as u64)?;
    let (top, stack_size) = program.stack_bounds();
    init_syscall_dispatch(size as u64, top, stack_size)?;
    block_dispatch();

    unsafe { program.enter() }
}
