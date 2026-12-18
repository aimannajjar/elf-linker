//! This moudle provides API to translate ELF structures from [crate::elf]
//! into higher-level abstraction.

use std::{
    fs::File,
    io::{BufRead, BufReader, Seek, SeekFrom},
    str::FromStr,
};

use crate::{
    elf::{
        header::ElfHeader, section::ElfSectionHeader, string_table::ElfStringTable,
        symbol::ElfSymbolTable,
    },
    object::{
        Relocation, SymbolDefFlags,
        error::RelocatableObjectError,
        relocation::RelocationType,
        section::{Section, SectionType},
        symbol::{Symbol, SymbolCell},
    },
    utils::Endianness,
};

#[derive(Debug, Clone, Copy)]
pub(crate) struct ObjectHeader {
    pub(crate) section_count: usize,
    pub(crate) section_offset: u64,
    pub(crate) section_entry_size: u64,
    pub(crate) endianness: Endianness,
    section_strtab_index: u16,
}

pub struct ElfObjectParser<'a> {
    reader: &'a mut BufReader<File>,
    header: Option<ObjectHeader>,
    section_string_table: Option<ElfStringTable>,
    symbol_table: Option<ElfSymbolTable>,
    symbol_string_table: Option<ElfStringTable>,
}

impl<'a> ElfObjectParser<'a> {
    pub fn new(reader: &'a mut BufReader<File>) -> Self {
        ElfObjectParser {
            reader,
            header: None,
            section_string_table: None,
            symbol_table: None,
            symbol_string_table: None,
        }
    }

    /// Retrieves the ElfStringTable from an ELF strtab section
    /// This does not validate this is a valid string table but the returned
    /// ElfStringTable provides safe read_string API
    fn retrieve_string_table(
        &mut self,
        section_index: u16,
    ) -> Result<ElfStringTable, RelocatableObjectError> {
        let strtab_section = self.read_elf_section(section_index)?;
        Ok(ElfStringTable::new(strtab_section.offset()))
    }

    // Reads in an ElfSectionHeader based on its index in section header table
    fn read_elf_section(&mut self, index: u16) -> Result<ElfSectionHeader, RelocatableObjectError> {
        let header = self.header.ok_or(RelocatableObjectError::HeaderNotParsed)?;
        self.reader.seek(SeekFrom::Start(
            header.section_offset + index as u64 * header.section_entry_size,
        ))?;
        Ok(ElfSectionHeader::from_reader(
            &mut self.reader,
            header.endianness,
        )?)
    }

    pub(crate) fn read_section(&mut self, index: u16) -> Result<Section, RelocatableObjectError> {
        let header = self.header.ok_or(RelocatableObjectError::HeaderNotParsed)?;

        // load section names string table if not already loaded
        if self.section_string_table.is_none() {
            self.section_string_table =
                Some(self.retrieve_string_table(header.section_strtab_index)?);
        }

        // read the raw ELF section and create the nicer Section abstraction
        let section_header = self.read_elf_section(index)?;
        let strtab = self.section_string_table.as_ref().unwrap();
        let name = strtab.read_string(&mut self.reader, section_header.name_index())?;
        let section_type = match section_header.section_type() {
            ElfSectionHeader::SHT_SYMTAB => SectionType::SymbolTable,
            ElfSectionHeader::SHT_STRTAB => SectionType::SymbolStringTable,
            ElfSectionHeader::SHT_DYNSYM => SectionType::DynamicSymbolTable,
            ElfSectionHeader::SHT_PROGBITS => SectionType::Program,
            ElfSectionHeader::SHT_REL => SectionType::Relocation,
            ElfSectionHeader::SHT_RELA => SectionType::RelocationWithAddend,
            other => {
                if name == ".bss" {
                    SectionType::Uninitialized
                } else {
                    SectionType::Other(other)
                }
            }
        };

        let section = Section::empty(&name, section_type).build();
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

    pub(crate) fn load_symbol_table(
        &mut self,
        section: &Section,
    ) -> Result<(), RelocatableObjectError> {
        let header = self.header.ok_or(RelocatableObjectError::HeaderNotParsed)?;
        self.symbol_table = Some(ElfSymbolTable::new(
            section.file_offset(),
            header.endianness,
        )?);

        Ok(())
    }

    pub(crate) fn read_symbol(
        &mut self,
        symbol_table_sction: &Section,
        string_table_sction: &Section,
        index: u64,
    ) -> Result<Symbol, RelocatableObjectError> {
        // load symbol table if not already loaded
        if self.symbol_table.is_none() {
            self.load_symbol_table(symbol_table_sction)?;
        }
        let symbol_table = self.symbol_table.as_ref().unwrap();

        // load symbol names string table if not already loaded
        if self.symbol_string_table.is_none() {
            self.symbol_string_table
                .replace(ElfStringTable::new(string_table_sction.file_offset()));
        }
        let string_table = self.symbol_string_table.as_ref().unwrap();

        let symbol = symbol_table.read_entry(&mut self.reader, index)?;
        let name = string_table.read_string(self.reader, symbol.name_index())?;

        // for COMMON symbols, value means alignment
        // and they must have zero section no
        // let mut alignment = 0;
        // if flags.contains(SymbolDefFlags::COMMON) {
        //     alignment = value;
        //     value = 0;
        //     if section_no != 0 {
        //         return Err(RelocatableObjectError::InvalidCommonSection(name));
        //     }
        // }

        Ok(Symbol::from_cell(SymbolCell {
            name,
            value: 0,
            alignment: 0,
            size: 0,
            section_no: 0,
            flags: SymbolDefFlags::empty(),
            section: None, // resolve section_no into Section type later
        }))
    }

    pub(crate) fn read_headers(&mut self) -> Result<ObjectHeader, RelocatableObjectError> {
        let elf_header = ElfHeader::from_reader(&mut self.reader)?;

        if !elf_header.is_magic_valid() {
            return Err(RelocatableObjectError::InvalidMagic(elf_header.magic()));
        }

        if !elf_header.is_reloctable() {
            return Err(RelocatableObjectError::FileNotRelocatable);
        }

        log::debug!("Section Header Size: {}", elf_header.section_entry_size());
        log::debug!("Program Header Size: {}", elf_header.program_header_size());
        log::debug!("Number of sections: {}", elf_header.section_count());

        let section_count = elf_header.section_count() as usize;
        let section_offset = elf_header.section_header_offset();
        let section_entry_size = elf_header.section_entry_size() as u64;
        let endianness = elf_header.endianness();
        let section_strtab_index = elf_header.section_strtab_index();

        let header = ObjectHeader {
            section_offset,
            section_count,
            section_entry_size,
            section_strtab_index,
            endianness,
        };
        self.header = Some(header);

        Ok(header)
    }
}
