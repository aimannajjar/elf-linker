use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
    num::ParseIntError,
    str::FromStr,
};

use crate::object::{
    Relocation,
    relocation::{RelocationType, RelocationTypeError},
    section::{Section, SectionFlags, SegmentFlagsError},
    symbol::{Symbol, SymbolCell, SymbolFlags, SymbolFlagsError},
};

#[derive(Debug)]
pub(crate) struct ObjectHeader {
    pub(crate) n_sections: usize,
    pub(crate) n_symbols: usize,
    pub(crate) n_relocations: usize,
}

impl ObjectHeader {
    const MAGIC: [u8; 4] = *b"LINK";
    const MAGIC_LENGTH: usize = ObjectHeader::MAGIC.len();
}

pub struct ObjectParser {
    reader: BufReader<File>,
}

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
    InvalidSegmentFlags(#[from] SegmentFlagsError),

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

impl ObjectParser {
    pub fn new(file: File) -> Self {
        ObjectParser {
            reader: BufReader::new(file),
        }
    }

    fn read_ascii_number(&mut self) -> Result<usize, ReadNumberError> {
        let mut count = [0u8; 2];
        self.reader.read_exact(&mut count)?;
        let _s = str::from_utf8(&count)?;
        str::from_utf8(&count)?
            .trim()
            .parse::<usize>()
            .map_err(|e| ReadNumberError::InvalidNumber(e))
    }

    pub(crate) fn read_section(&mut self) -> Result<Section, ParseError> {
        let mut line = String::new();
        self.reader.read_line(&mut line)?;

        let mut split = line.split_whitespace();
        let name = split.next().ok_or(ParseError::InvalidSectionName)?;
        let len = split.next().ok_or(ParseError::InvalidSectionLength)?;
        let len: usize = usize::from_str_radix(len, 16)?;
        let start = split.next().ok_or(ParseError::InvalidSectionStart)?;
        let start: usize = usize::from_str_radix(start, 16)?;
        let flags = split.next().ok_or(ParseError::InvalidSectionFlags)?;
        let flags = SectionFlags::from_str(flags)?;

        let section = Section::empty(name)
            .size(len)
            .start(start)
            .flags(flags)
            .build();

        Ok(section)
    }

    pub(crate) fn read_relocation(&mut self) -> Result<Relocation, ParseError> {
        let mut line = String::new();
        self.reader.read_line(&mut line)?;

        let mut splits = line.split_whitespace();
        let location = splits.next().ok_or(ParseError::InvalidRelocation)?.trim();
        let location: usize = usize::from_str_radix(location, 16)?;

        let section_no: usize = splits
            .next()
            .ok_or(ParseError::InvalidRelocation)?
            .trim()
            .parse()?;

        let reference_no: usize = splits
            .next()
            .ok_or(ParseError::InvalidRelocation)?
            .trim()
            .parse()?;

        let relocation_type = splits.next().ok_or(ParseError::InvalidRelocation)?;
        let relocation_type = RelocationType::from_str(relocation_type)?;

        Ok(Relocation {
            location,
            section_no,
            section: None,
            reference_no,
            reference: None,
            relocation_type,
        })
    }

    pub(crate) fn read_symbol(&mut self) -> Result<Symbol, ParseError> {
        let mut line = String::new();
        self.reader.read_line(&mut line)?;

        let mut splits = line.split_whitespace();
        let name = splits.next().ok_or(ParseError::InvalidSymbolName)?.into();

        let value = splits.next().ok_or(ParseError::InvalidSymbolValue)?.trim();
        let mut value: usize = usize::from_str_radix(value, 16)?;

        let size = splits.next().ok_or(ParseError::InvalidSymbolSize)?.trim();
        let size: usize = usize::from_str_radix(size, 16)?;

        let section_no: usize = splits
            .next()
            .ok_or(ParseError::InvalidSectionNumber)?
            .trim()
            .parse()?;

        let flags = splits.next().ok_or(ParseError::InvalidSymbolFlags)?;
        let flags = SymbolFlags::from_str(flags)?;

        // for COMMON symbols, value means alignment
        // and they must have zero section no
        let mut alignment = 0;
        if flags.contains(SymbolFlags::COMMON) {
            alignment = value;
            value = 0;
            if section_no != 0 {
                return Err(ParseError::InvalidCommonSection(name));
            }
        }

        Ok(Symbol::from_cell(SymbolCell {
            name,
            value,
            alignment,
            size,
            section_no,
            flags,
            section: None, // resolve section_no into Section type later
        }))
    }

    pub(crate) fn read_header(&mut self) -> Result<ObjectHeader, ParseError> {
        let mut magic = [0u8; ObjectHeader::MAGIC_LENGTH];
        self.reader.read_exact(&mut magic)?;

        if magic != ObjectHeader::MAGIC {
            return Err(ParseError::InvalidMagic);
        }

        self.reader.seek_relative(1)?; // \n

        let n_sections: usize = self
            .read_ascii_number()
            .map_err(|e| ParseError::InvalidSegmentCount(e))?;

        let n_symbols: usize = self
            .read_ascii_number()
            .map_err(|e| ParseError::InvalidSymbolCount(e))?;

        let n_relocations: usize = self
            .read_ascii_number()
            .map_err(|e| ParseError::InvalidRelocationCount(e))?;

        Ok(ObjectHeader {
            n_sections,
            n_symbols,
            n_relocations,
        })
    }
}
