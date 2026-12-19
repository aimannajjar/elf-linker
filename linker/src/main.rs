use std::path::PathBuf;

use anyhow::Result;

use linker::Linker;

// TODO: remove allow(dead_code) across project and check for dead code
// TODO: use Path/PathBuf for paths instead of strings across project
// TODO: review documentation especially library.rs after refactor
// TODO: normalize uses of usize vs u64 across project

fn main() -> Result<()> {
    env_logger::init();
    Linker::new()
        .add_object(PathBuf::from("test.o"))
        .add_object(PathBuf::from("test2.o"))
        .add_library(PathBuf::from("libexample"))
        .link()?;
    Ok(())
}
