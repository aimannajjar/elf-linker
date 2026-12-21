//! Script module implement GNU Linker Scripts parsing
//! and also the parsed [Script] abstraction that can be used to 
//! guide the linker

// pub(crate) mod lexer_n;
pub(crate) mod parser;
pub(crate) mod token;
pub(crate) mod error;


/// Script mainly indicate how the output linked object should be composed
#[derive(Debug, Default)]
#[allow(dead_code)]
pub(crate) struct Script {
    output_format: Vec<String>,
    output_arch: Option<String>,
    output_sections: Vec<String>,
    entry: Option<String>,
}


impl Script {
    pub(crate) fn empty() -> Self {
        Self::default()
    }
}


