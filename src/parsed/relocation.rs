#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RelocationType {
    None,
    Direct64,
    Relative32,
    ProcedureRelatve32,
}

#[derive(Debug)]
pub(crate) struct ParsedRelocation {
    pub offset: u64,
    pub addend: i64,
    pub section_index: u16,
    pub symbol_index: u32,
    pub relocation_type: RelocationType,
}
