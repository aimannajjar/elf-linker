pub mod object;

use crate::object::ObjectFile;
use anyhow::{Context, Result};

pub struct Linker;

const PAGE_SIZE: usize = 1 << 12;

impl Linker {
    pub fn link(filename: &str) -> Result<()> {
        let mut object_file = ObjectFile::open(filename)
            .context("failed to open object file: example")?
            .parse()
            .context("failed to parse object file")?;

        object_file.allocate_storage(PAGE_SIZE);
        
        println!("LINKED OBJECT: {:?}", object_file);

        Ok(())
    }
}
