use std::num::ParseIntError;

use crate::{
    elf::{
        header::ElfHeaderError, relocation::ElfRelaError, section::ElfSectionError,
        string_table::ElfStringTableError, symbol::ElfSymbolError,
    },
    parsed::section::SectionFlagsError,
};

#[derive(Debug, thiserror::Error)]
pub enum ParseObjectError {
    #[error("reached end of file unexpectedly")]
    IOError(#[from] std::io::Error),

    #[error("invalid magic header: {}", .0)]
    InvalidMagic(String),

    #[error("invalid string")]
    StringError(#[from] std::str::Utf8Error),

    #[error("invalid number")]
    InvalidNumber(#[from] ParseIntError),

    #[error("invalid section flags")]
    InvalidSegmentFlags(#[from] SectionFlagsError),

    #[error("ELF header error")]
    ElfHeaderError(#[from] ElfHeaderError),

    #[error("ELF file type is not reloctable, expected relocatable type")]
    FileNotRelocatable,

    #[error("BUG: cannot parse sections before parsing header")]
    HeaderNotParsed,

    #[error("error while reading in an ELF section")]
    ElfSectionError(#[from] ElfSectionError),

    #[error("error while reading in an ELF relocation table")]
    ElfRelError(#[from] ElfRelaError),

    #[error("error while reading a string from string table")]
    ElfStringTableError(#[from] ElfStringTableError),

    #[error("could not find symbol table or its string table in object file")]
    SymbolTableNotFound,

    #[error("error while reading from ELF symbol table")]
    ElfSymbolTableError(#[from] ElfSymbolError),

    #[error("Symbol '{}': could not resolve its section index: {}", .0, .1)]
    SymbolSectionResolveError(String, u16),

    #[error("Relocation with offset '{:08X}': could not resolve its section index: {}", .0, .1)]
    RelocationSectionResolveError(u64, u16),
}
