use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RelocationType {
    None,
    Direct64,
    Relative32,
    ProcedureRelatve32,
}

#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct ParsedRelocation {
    pub offset: u64,
    pub addend: i64,
    pub section_index: u16,
    pub symbol_index: u32,
    pub relocation_type: RelocationType,
}

impl ParsedRelocation {
    pub(crate) fn display_header() -> String {
        format!(
            "{:<20} {:<8} {:<15} {:<20}",
            "SECTION", "OFFSET", "TYPE", "SYMBOL"
        )
    }
}

impl fmt::Display for ParsedRelocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        write!(
            f,
            "{:<20} {:08X} {:<15} {:<20}",
            "-",
            self.offset,
            format!("{:?}", self.relocation_type),
            "-",
        )
    }
}
