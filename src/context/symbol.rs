use crate::context::InputSectionId;

pub(crate) struct SymbolId;

#[derive(Debug)]
pub(crate) struct Symbol {
    pub name: String,
    pub value: u64,
    pub alignment: u64,
    pub size: u64,
    pub section_index: usize,
    // pub symbol_type: SymbolType,
    pub section: Option<InputSectionId>,
    // pub flags: SymbolDefFlags,
}

