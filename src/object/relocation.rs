use std::str::FromStr;

use crate::object::{section::Section, symbol::Symbol};

#[derive(Debug)]
#[allow(dead_code)]
pub struct RelocationType(u32);

#[derive(Debug, thiserror::Error)]
pub enum RelocationTypeError {
    #[error("invalid relocation type {}", .0)]
    ParseError(String),
}

impl RelocationType {
    pub const ABS_4BYTE: Self = Self(1 << 1);
    pub const REL_4BYTE: Self = Self(1 << 2);
}

impl FromStr for RelocationType {
    type Err = RelocationTypeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "A4" => Ok(RelocationType::ABS_4BYTE),
            "R4" => Ok(RelocationType::REL_4BYTE),
            _ => Err(RelocationTypeError::ParseError(s.into())),
        }
    }
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Relocation {
    pub location: usize,
    pub section_no: usize,
    pub section: Option<Section>,
    pub reference_no: usize,
    pub reference: Option<Symbol>,
    pub relocation_type: RelocationType,
}
