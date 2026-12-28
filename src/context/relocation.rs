use crate::object::RelocationType;

pub(crate) struct RelocationId;

#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct ParsedRelocation {
    pub offset: u64,
    pub addend: i64,
    pub section_no: u16,
    pub symbol_no: u64,
    pub relocation_type: RelocationType,
}
