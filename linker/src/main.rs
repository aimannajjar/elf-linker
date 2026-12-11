use anyhow::{Context, Result};
use linker::object::ObjectFile;

fn main() -> Result<()> {
    let object_file = ObjectFile::open("example")
        .context("failed to open object file: example")?
        .parse()
        .context("failed to parse object file")?;

    println!("PARSED: {:?}", object_file);

    Ok(())
}
