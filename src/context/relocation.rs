use std::fmt;

use crate::{
    context::SymbolId,
    parsed::{ParsedRelocation, relocation::RelocationType},
};

#[derive(Debug)]
pub(crate) struct Relocation {
    pub(crate) offset: u64,
    pub(crate) addend: i64,
    pub(crate) section_index: u16,
    pub(crate) symbol_index: u32,
    pub(crate) relocation_type: RelocationType,
    pub(crate) symbol: SymbolId,
}

// TODO: consider use shared type with parsed domain
impl Relocation {
    pub(crate) fn from_parsed(value: ParsedRelocation, symbol: SymbolId) -> Self {
        Self {
            offset: value.offset,
            addend: value.addend,
            section_index: value.section_index,
            symbol_index: value.symbol_index,
            relocation_type: value.relocation_type,
            symbol,
        }
    }
}

impl fmt::Display for Relocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:6} {:08X} {:<25} {:6}",
            self.section_index,
            self.offset,
            format!("{:?}", self.relocation_type),
            self.symbol_index,
        )
    }
}
