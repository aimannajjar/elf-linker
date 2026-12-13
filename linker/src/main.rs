use anyhow::Result;
use linker::Linker;

fn main() -> Result<()> {
    env_logger::init();
    Linker::link(&"example")?;
    Ok(())
}
