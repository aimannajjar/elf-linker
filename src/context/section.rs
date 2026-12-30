use std::fmt;

use crate::{
    context::{SymbolId, input::InputObjectId},
    parsed::{
        ParsedInputSection,
        section::{SectionFlags, SectionType},
    },
};

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub(crate) struct InputSectionId(pub(super) InputObjectId, pub(super) u16 /* section index */);

impl InputSectionId {
    pub(crate) fn object_id(&self) -> InputObjectId {
        self.0
    }
}

#[derive(Debug)]
pub(crate) struct InputSection {
    pub(crate) _index: u16, /* preserve in case needed later */
    pub(crate) name: String,
    pub(crate) size: u64,
    pub(crate) start: u64,
    pub(crate) flags: SectionFlags,
    pub(crate) file_offset: u64,
    pub(crate) section_type: SectionType,
    pub(crate) _info: u32, /* preserve in case needed later */
    pub(crate) symbols: Vec<SymbolId>,
}
impl InputSection {
    pub(crate) fn add_symbol(&mut self, symbol_id: SymbolId) {
        self.symbols.push(symbol_id);
    }

    pub(crate) fn display_header() -> String {
        format!("{:<20} {:<8} {:<8} {:<8} {:<25}", "NAME", "OFFSET", "START", "SIZE", "TYPE",)
    }
}

impl From<ParsedInputSection> for InputSection {
    fn from(value: ParsedInputSection) -> Self {
        InputSection {
            _index: value.index,
            name: value.name,
            size: value.size,
            start: value.start,
            flags: value.flags,
            file_offset: value.file_offset,
            section_type: value.section_type,
            _info: value.info,
            symbols: Vec::new(),
        }
    }
}

impl fmt::Display for InputSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:<20} {:08X} {:08X} {:06X}\t{:25} (Ref: {:>p})",
            self.name,
            self.file_offset,
            self.start,
            self.size,
            format!("{:?}", self.section_type),
            self
        )
    }
}
