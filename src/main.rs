use std::path::PathBuf;

use anyhow::Result;

use elf_linker::Linker;

// TODO: remove allow(dead_code) across project and check for dead code

fn main() -> Result<()> {
    env_logger::init();
    Linker::new("./example/script.ld".into())?
        .add_object(PathBuf::from("./example/test1.o"))
        .add_object(PathBuf::from("./example/test2.o"))
        // .add_library(PathBuf::from("libexample"))
        .link()?;
    Ok(())
}
