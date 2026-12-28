use crate::{
    context::InputSectionId,
    parsed::symbol::{ParsedSymbol, SymbolDefFlags, SymbolType},
};

#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy)]
pub(crate) struct SymbolId {
    pub(super) section: InputSectionId,
    pub(super) symbol_index: u32,
}

impl SymbolId {
    pub(super) fn new(section: InputSectionId, symbol_index: u32) -> Self {
        Self {
            section,
            symbol_index,
        }
    }
}

#[derive(Debug)]
pub(crate) struct Symbol {
    pub(crate) name: String,
    pub(crate) value: u64,
    pub(crate) alignment: u64,
    pub(crate) size: u64,
    pub(crate) section_index: u16,
    pub(crate) symbol_type: SymbolType,
    pub(crate) flags: SymbolDefFlags,
}

impl From<ParsedSymbol> for Symbol {
    fn from(value: ParsedSymbol) -> Self {
        Symbol {
            name: value.name,
            value: value.value,
            alignment: value.alignment,
            size: value.size,
            section_index: value.section_index,
            symbol_type: value.symbol_type,
            flags: value.flags,
        }
    }
}
