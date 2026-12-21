use std::path::PathBuf;

use anyhow::Result;

use linker::Linker;

// TODO: remove allow(dead_code) across project and check for dead code
// TODO: normalize uses of usize vs u64 across project

// fn main() -> Result<()> {
//     env_logger::init();
//     Linker::new("./example/script.ld".into())?
//         .add_object(PathBuf::from("./example/test.o"))
//         .add_object(PathBuf::from("./example/test2.o"))
//         // .add_library(PathBuf::from("libexample"))
//         .link()?;
//     Ok(())
// }

use simple_lexer::{TokenDefinition, TokenMatch};
use simple_lexer_macros::Tokenize;

