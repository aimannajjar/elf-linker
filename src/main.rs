use std::path::PathBuf;

use anyhow::Result;

use elf_linker::Linker;

// TODO: remove allow(dead_code) across project and check for dead code

fn main() -> Result<()> {
    env_logger::init();
    Linker::new("./example/script.ld".into())?
        .add_object(PathBuf::from("./example/freestanding.o"))
        // .add_object(PathBuf::from("./example/test-libc.o"))
        // .add_object(PathBuf::from("/nix/store/r3hvhzl5fxhrgn0rfy5g7rda17702pj4-glibc-2.44-57/lib/crt1.o"))
        // .add_object(PathBuf::from("/nix/store/fiqpc99pyrc1g89rpw38yraxgqzysvdp-musl-1.2.6/lib/Scrt1.o"))
        // .add_object(PathBuf::from("./example/test1.o"))
        // .add_object(PathBuf::from("./example/test2.o"))
        // .add_library(PathBuf::from("/nix/store/f6nq127mf54hzm9216w047mbd5a134sp-musl-static-x86_64-unknown-linux-musl-1.2.6/lib/libc.a"))
        .link()?;
    Ok(())
}
