use crate::{
    context::input::InputObjectId,
    parsed::{
        ParsedInputSection,
        section::{SectionFlags, SectionType},
    },
};

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub(crate) struct InputSectionId {
    input_object: InputObjectId,
    section_index: u16,
}

impl InputSectionId {
    pub(super) fn new(input_object: InputObjectId, section_index: u16) -> Self {
        InputSectionId {
            input_object,
            section_index,
        }
    }
}

#[derive(Debug)]
pub(crate) struct InputSection {
    pub(crate) index: u16,
    pub(crate) name: String,
    pub(crate) size: u64,
    pub(crate) start: u64,
    pub(crate) flags: SectionFlags,
    pub(crate) file_offset: u64,
    pub(crate) section_type: SectionType,
    pub(crate) info: u32,
}

impl From<ParsedInputSection> for InputSection {
    fn from(value: ParsedInputSection) -> Self {
        InputSection {
            index: value.index,
            name: value.name,
            size: value.size,
            start: value.start,
            flags: value.flags,
            file_offset: value.file_offset,
            section_type: value.section_type,
            info: value.info,
        }
    }
}
