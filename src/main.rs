use anyhow::ensure;
use bsdonlinux::{execute_elf, reexecute};

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args_os();
    if args.next().as_deref() == Some(std::ffi::OsStr::new("bsdonlinux:execve")) {
        let path = args
            .next()
            .ok_or_else(|| anyhow::anyhow!("Missing executable path"))?;
        return reexecute(&path, &args.collect::<Vec<_>>());
    }

    let args = args
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    ensure!(!args.is_empty(), "Missing executable path");

    execute_elf(args)
}
