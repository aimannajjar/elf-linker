use std::num::ParseIntError;

use crate::object::{relocation::RelocationTypeError, section::SectionFlagsError, symbol::SymbolFlagsError};

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("reached end of file unexpectedly")]
    IOError(#[from] std::io::Error),

    #[error("invalid magic header")]
    InvalidMagic,

    #[error("invalid section count number")]
    InvalidSegmentCount(ReadNumberError),

    #[error("invalid symbols count number")]
    InvalidSymbolCount(ReadNumberError),

    #[error("invalid relocations count number")]
    InvalidRelocationCount(ReadNumberError),

    #[error("invalid section name")]
    InvalidSectionName,

    #[error("invalid section length")]
    InvalidSectionLength,

    #[error("invalid section start address")]
    InvalidSectionStart,

    #[error("invalid section flags")]
    InvalidSectionFlags,

    #[error("invalid string")]
    StringError(#[from] std::str::Utf8Error),

    #[error("invalid number")]
    InvalidNumber(#[from] ParseIntError),

    #[error("invalid section flags")]
    InvalidSegmentFlags(#[from] SectionFlagsError),

    #[error("invalid symbol name")]
    InvalidSymbolName,

    #[error("invalid symbol value")]
    InvalidSymbolValue,

    #[error("invalid symbol size")]
    InvalidSymbolSize,

    #[error("invalid section number in symbol table")]
    InvalidSectionNumber,

    #[error("invalid symbol flags")]
    InvalidSymbolFlags,

    #[error("invalid symbol flags")]
    ParseSymbolFlags(#[from] SymbolFlagsError),

    #[error("invalid relocation specification")]
    InvalidRelocation,

    #[error("invalid relocation type")]
    RelocationTypeError(#[from] RelocationTypeError),

    #[error("insufficent section size for section {}", .0)]
    SectionSizeInsufficient(usize),

    #[error("common symbol `{}` cannot have nonzero section", .0)]
    InvalidCommonSection(String),
}

#[derive(Debug, thiserror::Error)]
pub enum ReadNumberError {
    #[error("invalid string")]
    StringError(#[from] std::str::Utf8Error),

    #[error("invalid number")]
    InvalidNumber(#[from] ParseIntError),

    #[error("invalid number")]
    IOError(#[from] std::io::Error),
}

