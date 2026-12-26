use std::{io, num::ParseIntError};

use crate::{
    elf::{
        header::ElfHeaderError, relocation::ElfRelaError, section::ElfSectionError, string_table::ElfStringTableError, symbol::ElfSymbolError
    },
    library::error::LibraryError,
    object::{
        section::{MergeError, SectionFlagsError},
        segment::SegmentError,
        symbol::{SymbolDefFlags, SymbolError},
    },
    utils::ParseError,
};

#[allow(dead_code)]
#[derive(Debug, thiserror::Error)]
pub enum RelocatableObjectError {
    #[error("reached end of file unexpectedly")]
    IOError(#[from] std::io::Error),

    #[error("invalid magic header: {}", .0)]
    InvalidMagic(String),

    #[error("invalid section count number")]
    InvalidSegmentCount(ParseError),

    #[error("invalid symbols count number")]
    InvalidSymbolCount(ParseError),

    #[error("invalid relocations count number")]
    InvalidRelocationCount(ParseError),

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

    #[error("invalid relocation specification")]
    InvalidRelocation,

    #[error("insufficent section size for section {}", .0)]
    SectionSizeInsufficient(usize),

    #[error("common symbol `{}` cannot have nonzero section", .0)]
    InvalidCommonSection(String),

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
    SymbolSectionResolveError(String, usize),

    #[error("Relocation with offset '{:08X}': could not resolve its section index: {}", .0, .1)]
    RelocationSectionResolveError(u64, u16),
}

#[allow(dead_code)]
#[derive(Debug, thiserror::Error)]
pub(crate) enum LoadableObjectError {
    #[error("cannot add more objects after merging section table")]
    AddAfterMerge,

    #[error("cannot allocate storage for sections before merging")]
    AllocateBeforeMerge,

    #[error("cannot merge sections more than once")]
    AlreadyMerged,

    #[error("error merging sections")]
    MergeError(#[from] MergeError),

    #[error("multiple definitions found of symbol `{}`", .0)]
    MultipleSymbolDefinitions(String),

    #[error("symbol resolution error")]
    SymbolResolveError(#[from] SymbolError),

    #[error("error while loading an object from library")]
    LibraryObjectLoadError(#[from] LibraryError),

    #[error("BUG: no duplicate resolver found for two symbols with def flags: {:?} and {:?}", .0, .1)]
    ResolverUndefined(SymbolDefFlags, SymbolDefFlags),

    #[error("Sections defined before any SEGMENT_START")]
    NoSegments,

    #[error("Segments can only have literal addresses or location counter")]
    SegmentInvalidLocation,

    #[error("SegmentError")]
    SegmentError(#[from] SegmentError),

    #[error("i/o error while writing object")]
    IOError(#[from] io::Error),

    #[error("BUG: source section not set")]
    NoSource,

    #[error("section size in header larger than actual content")]
    SectionSizeDiscrapency,

    #[error("entry symbol is not set; please set it with ENTRY directive")]
    EntryNotSet,

    #[error("entry symbol '{}' is undefined", .0)]
    EntryUndefined(String),

    #[error("failed to apply a relocation: unresolved symbol")]
    SymbolUnresolved,
}
