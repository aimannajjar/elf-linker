use crate::{
    context::{InputObjectId, InputSectionId},
    parsed::symbol::{ParsedSymbol, SymbolDefFlags, SymbolType},
};

#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy)]
pub(crate) enum SymbolId {
    ObjectSymbol(InputObjectId, u32),
    LinkerSymbol(u64),
}

impl SymbolId {
    // pub(super) fn new(object: InputObjectId, symbol_index: u32) -> Self {
    //     Self {
    //         object,
    //         symbol_index,
    //     }
    // }
}

#[derive(Debug)]
pub(crate) struct Symbol {
    pub(crate) name: String,
    pub(crate) value: u64,
    pub(crate) alignment: u64,
    pub(crate) size: u64,
    pub(crate) symbol_type: SymbolType,
    pub(crate) flags: SymbolDefFlags,
    pub(crate) section: Option<InputSectionId>,
}

impl From<ParsedSymbol> for Symbol {
    fn from(value: ParsedSymbol) -> Self {
        Symbol {
            name: value.name,
            value: value.value,
            alignment: value.alignment,
            size: value.size,
            symbol_type: value.symbol_type,
            flags: value.flags,
            section: None,
        }
    }
}
