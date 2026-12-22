//! Script module implement GNU Linker Scripts parsing
//! and also the parsed [Script] abstraction that can be used to
//! guide the linker

// pub(crate) mod lexer_n;
pub(crate) mod error;
pub(crate) mod parser;
pub(crate) mod token;

/// Script mainly indicate how the output linked object should be composed
#[derive(Debug, Default)]
#[allow(dead_code)]
pub(crate) struct Script {
    pub(crate) output_format: Vec<String>,
    pub(crate) output_arch: Option<String>,
    pub(crate) entry: Option<String>,
    pub(crate) steps: Vec<BuildStep>,
}

#[derive(Debug)]
pub(crate) struct Expression(pub(crate) Vec<Location>);

#[derive(Debug)]
pub(crate) struct SectionDefinition {
    pub(crate) name: String,
    pub(crate) rules: Vec<InputRule>,
}

#[derive(Debug)]
pub(crate) enum InputRule {
    MergeSections(String), // TODO: allow multiple patterns per merge rule
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Location {
    CurrentCounter,
    Literal(u64),
    AlignCounter(u64),
    SizeOfHeaders,
}

#[derive(Debug)]
pub(crate) enum BuildStep {
    DefineSegment(String, Location),
    DefineSymbol(String, Expression),
    DefineSection(SectionDefinition),
    UpdateCounter(Expression),
}

impl Script {
    pub(crate) fn empty() -> Self {
        Self::default()
    }
}
