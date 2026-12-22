//! This moudle provides API to translate ELF structures from [crate::elf]
//! into higher-level abstraction.

use std::{
    fs::File,
    io::{BufRead, BufReader, Seek, SeekFrom},
    str::FromStr,
};

use crate::{
    elf::{
        header::ElfHeader,
        section::ElfSectionHeader,
        string_table::ElfStringTable,
        symbol::{ElfSymbol, ElfSymbolTable},
    },
    object::{
        Relocation, SymbolDefFlags,
        error::RelocatableObjectError,
        relocation::RelocationType,
        section::{Section, SectionType},
        symbol::{Symbol, SymbolCell, SymbolType},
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
            ElfSectionHeader::SHT_STRTAB => {
                if name == ".strtab" {
                    SectionType::SymbolStringTable
                } else if name == ".shstrtab" {
                    SectionType::SectionStringTable
                } else {
                    SectionType::StringTable
                }
            }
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

        let section = Section::empty(&name, section_type)
            .size(section_header.size())
            .file_offset(section_header.offset())
            .build();
        Ok(section)
    }

    #[allow(dead_code)]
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
    ) -> Result<Option<Symbol>, RelocatableObjectError> {
        // if index exceeds symbol count, return None, it's not an error
        // because this API doesn't expose symbol count to caller and they rely on
        // this mechaism (encountering None) to stop reading
        // load symbol table if not already loaded
        let count = symbol_table_sction.size() / ElfSymbolTable::entry_size();
        if index + 1 > count as u64 {
            return Ok(None);
        }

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

        // parse symbol and fields into higher-level Symbol
        let symbol = symbol_table.read_entry(&mut self.reader, index)?;
        let name = string_table.read_string(self.reader, symbol.name_index())?;
        let symbol_type = match symbol.symbol_type() {
            ElfSymbol::STT_NOTYPE => SymbolType::NoType,
            ElfSymbol::STT_FUNC => SymbolType::Function,
            ElfSymbol::STT_FILE => SymbolType::File,
            ElfSymbol::STT_SECTION => SymbolType::Section,
            ElfSymbol::STT_OBJECT => SymbolType::Object,
            t => SymbolType::Other(t),
        };

        let flags = match symbol.sh_index() {
            ElfSectionHeader::SHN_ABS => SymbolDefFlags::ABSOLUTE,
            ElfSectionHeader::SHN_UNDEF => SymbolDefFlags::UNDEFINED,
            ElfSectionHeader::SHN_COMMON => SymbolDefFlags::COMMON,
            other => {
                if (other & 0x0f) >> 2 == 0xff {
                    SymbolDefFlags::OTHER_SPECIAL
                } else {
                    SymbolDefFlags::DEFINED
                }
            }
        };

        let section_index = symbol.sh_index() as usize;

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

        Ok(Some(Symbol::from_cell(SymbolCell {
            name,
            symbol_type,
            value: 0,
            alignment: 0,
            size: 0,
            section_index,
            flags,
            section: None, // resolve section_no into Section type later
        })))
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
