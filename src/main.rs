use std::path::Path;

use bsdonlinux::execute_elf;

fn main() -> anyhow::Result<()> {
    execute_elf(Path::new("./hello"))
}
