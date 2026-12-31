use std::path::PathBuf;

use anyhow::Result;

use elf_linker::Linker;

// TODO: remove allow(dead_code) across project and check for dead code
// TODO: update rustdocs

fn main() -> Result<()> {
    env_logger::init();
    Linker::new("./tests/script.ld".into())?
        // freestanding test simple linking/pc32 patching
        .add_object(PathBuf::from("./tests/freestanding.o"))

        // full libc test with custom entry
        // .add_object(PathBuf::from("./tests/libc-nostart.o"))
        // .add_library(PathBuf::from("/nix/store/f6nq127mf54hzm9216w047mbd5a134sp-musl-static-x86_64-unknown-linux-musl-1.2.6/lib/libc.a"))
        
        // full libc test with start files
        // .add_object(PathBuf::from("./tests/libc.o"))
        // .add_object(PathBuf::from("/nix/store/r3hvhzl5fxhrgn0rfy5g7rda17702pj4-glibc-2.44-57/lib/crt1.o"))
        // .add_library(PathBuf::from("/nix/store/f6nq127mf54hzm9216w047mbd5a134sp-musl-static-x86_64-unknown-linux-musl-1.2.6/lib/libc.a"))

        .link()?;
    Ok(())
}
