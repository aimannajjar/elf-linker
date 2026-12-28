use crate::parsed::{ParsedRelocation, relocation::RelocationType};

#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct Relocation {
    pub(super) offset: u64,
    pub(super) addend: i64,
    pub(super) section_index: u16,
    pub(super) symbol_index: u32,
    pub(super) relocation_type: RelocationType,
}

// TODO: consider use shared type with parsed domain
impl From<ParsedRelocation> for Relocation {
    fn from(value: ParsedRelocation) -> Self {
        Self {
            offset: value.offset,
            addend: value.addend,
            section_index: value.section_index,
            symbol_index: value.symbol_index,
            relocation_type: value.relocation_type,
        }
    }
}
