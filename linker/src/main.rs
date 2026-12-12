use anyhow::Result;
use linker::Linker;

fn main() -> Result<()> {
    Linker::link(&"example")?;
    Ok(())
}
