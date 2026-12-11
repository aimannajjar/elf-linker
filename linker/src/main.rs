use anyhow::{Context, Result};
use linker::{Linker, object::ObjectFile};

fn main() -> Result<()> {
    Linker::link(&"example")?;
    Ok(())
}
