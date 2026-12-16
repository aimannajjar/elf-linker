use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
    str::FromStr,
};

use crate::{
    elf::types::ElfHeader,
    object::{
        Relocation,
        error::RelocatableObjectError,
        relocation::RelocationType,
        section::{Section, SectionFlags},
        symbol::{Symbol, SymbolCell, SymbolDefFlags},
    },
    utils::ParseUtils,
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

pub struct ObjectParser<'a> {
    reader: &'a mut BufReader<File>,
}

impl<'a> ObjectParser<'a> {
    pub fn from_buffer(reader: &'a mut BufReader<File>) -> Self {
        ObjectParser { reader }
    }

    pub(crate) fn read_section(&mut self) -> Result<Section, RelocatableObjectError> {
        let mut line = String::new();
        self.reader.read_line(&mut line)?;

        let mut split = line.split_whitespace();
        let name = split
            .next()
            .ok_or(RelocatableObjectError::InvalidSectionName)?;
        let len = split
            .next()
            .ok_or(RelocatableObjectError::InvalidSectionLength)?;
        let len: usize = usize::from_str_radix(len, 16)?;
        let start = split
            .next()
            .ok_or(RelocatableObjectError::InvalidSectionStart)?;
        let start: usize = usize::from_str_radix(start, 16)?;
        let flags = split
            .next()
            .ok_or(RelocatableObjectError::InvalidSectionFlags)?;
        let flags = SectionFlags::from_str(flags)?;

        let section = Section::empty(name)
            .size(len)
            .start(start)
            .flags(flags)
            .build();

        Ok(section)
    }

    pub(crate) fn read_relocation(&mut self) -> Result<Relocation, RelocatableObjectError> {
        let mut line = String::new();
        self.reader.read_line(&mut line)?;

        let mut splits = line.split_whitespace();
        let location = splits
            .next()
            .ok_or(RelocatableObjectError::InvalidRelocation)?
            .trim();
        let location: usize = usize::from_str_radix(location, 16)?;

        let section_no: usize = splits
            .next()
            .ok_or(RelocatableObjectError::InvalidRelocation)?
            .trim()
            .parse()?;

        let reference_no: usize = splits
            .next()
            .ok_or(RelocatableObjectError::InvalidRelocation)?
            .trim()
            .parse()?;

        let relocation_type = splits
            .next()
            .ok_or(RelocatableObjectError::InvalidRelocation)?;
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

    pub(crate) fn read_symbol(&mut self) -> Result<Symbol, RelocatableObjectError> {
        let mut line = String::new();
        self.reader.read_line(&mut line)?;

        let mut splits = line.split_whitespace();
        let name = splits
            .next()
            .ok_or(RelocatableObjectError::InvalidSymbolName)?
            .into();

        let value = splits
            .next()
            .ok_or(RelocatableObjectError::InvalidSymbolValue)?
            .trim();
        let mut value: usize = usize::from_str_radix(value, 16)?;

        let size = splits
            .next()
            .ok_or(RelocatableObjectError::InvalidSymbolSize)?
            .trim();
        let size: usize = usize::from_str_radix(size, 16)?;

        let section_no: usize = splits
            .next()
            .ok_or(RelocatableObjectError::InvalidSectionNumber)?
            .trim()
            .parse()?;

        let flags = splits
            .next()
            .ok_or(RelocatableObjectError::InvalidSymbolFlags)?;
        let flags = SymbolDefFlags::from_str(flags)?;

        // for COMMON symbols, value means alignment
        // and they must have zero section no
        let mut alignment = 0;
        if flags.contains(SymbolDefFlags::COMMON) {
            alignment = value;
            value = 0;
            if section_no != 0 {
                return Err(RelocatableObjectError::InvalidCommonSection(name));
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

    pub(crate) fn read_elf_header(&mut self) -> Result<ElfHeader, RelocatableObjectError> {
        let mut magic = [0u8; ObjectHeader::MAGIC_LENGTH];
        self.reader.read_exact(&mut magic)?;
    }

    pub(crate) fn read_header(&mut self) -> Result<ObjectHeader, RelocatableObjectError> {
        let mut magic = [0u8; ObjectHeader::MAGIC_LENGTH];
        self.reader.read_exact(&mut magic)?;

        if magic != ObjectHeader::MAGIC {
            return Err(RelocatableObjectError::InvalidMagic(
                String::from_utf8_lossy(&magic).to_string(),
            ));
        }

        self.reader.seek_relative(1)?; // \n

        let n_sections: usize = ParseUtils::read_ascii_number(&mut self.reader, 2)
            .map_err(|e| RelocatableObjectError::InvalidSegmentCount(e))?;

        let n_symbols: usize = ParseUtils::read_ascii_number(&mut self.reader, 2)
            .map_err(|e| RelocatableObjectError::InvalidSymbolCount(e))?;

        let n_relocations: usize = ParseUtils::read_ascii_number(&mut self.reader, 2)
            .map_err(|e| RelocatableObjectError::InvalidRelocationCount(e))?;

        Ok(ObjectHeader {
            n_sections,
            n_symbols,
            n_relocations,
        })
    }
}
