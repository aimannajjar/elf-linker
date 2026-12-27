use std::{fmt, rc::Rc};

use crate::object::{section::InputSection, symbol::Symbol};

#[derive(Debug, PartialEq, Eq)]
pub enum RelocationType {
    None,
    Direct64,
    Relative32,
    ProcedureRelatve32,
}

#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct Relocation {
    pub offset: u64,
    pub addend: i64,
    pub section_no: u16,
    pub section: Option<Rc<InputSection>>,
    pub symbol_no: u64,
    pub symbol: Option<Rc<Symbol>>,
    pub relocation_type: RelocationType,
}

impl Relocation {
    pub(crate) fn display_header() -> String {
        format!(
            "{:<20} {:<8} {:<15} {:<20}",
            "SECTION", "OFFSET", "TYPE", "SYMBOL"
        )
    }
}

impl fmt::Display for Relocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let section_name = match &self.section {
            Some(s) => &*s.name(),
            None => "-",
        };

        let symbol_name = match &self.symbol {
            Some(s) => &*s.name(),
            None => "-",
        };

        write!(
            f,
            "{:<20} {:08X} {:<15} {:<20}",
            section_name,
            self.offset,
            format!("{:?}", self.relocation_type),
            symbol_name,
        )
    }
}
