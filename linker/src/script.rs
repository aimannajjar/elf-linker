//! Script module implement GNU Linker Scripts parsing
//! and also the parsed [Script] abstraction that can be used to 
//! guide the linker

// pub(crate) mod lexer_n;
pub(crate) mod parser;
pub(crate) mod token;


/// Script mainly indicate how the output linked object should be composed
#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct Script {
    output_sections: Vec<String>,
}


