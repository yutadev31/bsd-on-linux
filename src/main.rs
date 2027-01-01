use std::env::args;

use anyhow::ensure;
use bsdonlinux::execute_elf;

fn main() -> anyhow::Result<()> {
    let args = args().skip(1).collect::<Vec<_>>();
    ensure!(!args.is_empty(), "Missing executable path");

    execute_elf(args)
}
