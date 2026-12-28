use crate::{
    context::input::InputObjectId,
    object::section::{SectionFlags, SectionType},
};

#[derive(Hash, Debug)]
pub(crate) struct InputSectionId {
    input_object: InputObjectId,
    section_index: u16,
}

#[derive(Debug)]
pub(crate) struct InputSection {
    pub(crate) section_no: u16,
    pub(crate) name: String,
    pub(crate) size: u64,
    pub(crate) start: u64,
    pub(crate) flags: SectionFlags,
    pub(crate) file_offset: u64,
    pub(crate) section_type: SectionType,
    pub(crate) info: u32,
}
