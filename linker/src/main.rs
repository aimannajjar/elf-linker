use std::path::PathBuf;

use anyhow::Result;

use linker::Linker;

// TODO: remove allow(dead_code) across project and check for dead code
// TODO: use Path/PathBuf for paths instead of strings across project
// TODO: review documentation especially library.rs after refactor

fn main() -> Result<()> {
    env_logger::init();
    Linker::new()
        .add_object(PathBuf::from("example"))
        .add_library(PathBuf::from("libexample"))
        .link()?;
    Ok(())
}
