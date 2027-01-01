use std::env::args;

use bsdonlinux::execute_elf;

fn main() -> anyhow::Result<()> {
    let mut args = args();
    args.next();

    let args = args.collect::<Vec<_>>();
    execute_elf(args[0].clone(), args)
}
