//! This moudle provides API to translate ELF structures from [crate::elf]
//! into higher-level abstraction.

use std::{
    fs::File,
    io::{BufReader, Seek, SeekFrom},
    rc::Rc,
};

use crate::{
    elf::{
        header::ElfHeader,
        relocation::{ElfRela, ElfRelaInner},
        section::ElfSectionHeader,
        string_table::ElfStringTable,
        symbol::{ElfSymbol, ElfSymbolTable},
    },
    parsed::{
        error::ParseObjectError,
        input::ParsedSymbol,
        relocation::{ParsedRelocation, RelocationType},
        section::{ParsedInputSection, SectionFlags, SectionType},
        symbol::{SymbolDefFlags, SymbolType},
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
    ) -> Result<ElfStringTable, ParseObjectError> {
        let strtab_section = self.read_elf_section(section_index)?;
        Ok(ElfStringTable::new(strtab_section.offset()))
    }

    // Reads in an ElfSectionHeader based on its index in section header table
    fn read_elf_section(&mut self, index: u16) -> Result<ElfSectionHeader, ParseObjectError> {
        let header = self.header.ok_or(ParseObjectError::HeaderNotParsed)?;
        self.reader.seek(SeekFrom::Start(
            header.section_offset + index as u64 * header.section_entry_size,
        ))?;
        Ok(ElfSectionHeader::from_reader(&mut self.reader, header.endianness)?)
    }

    pub(crate) fn read_section(
        &mut self,
        index: u16,
    ) -> Result<ParsedInputSection, ParseObjectError> {
        let header = self.header.ok_or(ParseObjectError::HeaderNotParsed)?;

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

        let mut flags = SectionFlags::empty();
        if section_header.sh_flags() & ElfSectionHeader::SHF_WRITE != 0 {
            flags |= SectionFlags::WRITE;
        }
        if section_header.sh_flags() & ElfSectionHeader::SHF_ALLOC != 0 {
            flags |= SectionFlags::READ;
        }
        if section_header.sh_flags() & ElfSectionHeader::SHF_EXECINSTR != 0 {
            flags |= SectionFlags::EXEC;
        }

        let section = ParsedInputSection::empty(index, &name, section_type)
            .size(section_header.size())
            .info(section_header.sh_info())
            .file_offset(section_header.offset())
            .flags(flags)
            .build();
        Ok(section)
    }

    pub(crate) fn read_relocation_table(
        &mut self,
        section: &ParsedInputSection,
    ) -> Result<Vec<ParsedRelocation>, ParseObjectError> {
        self.reader.seek(SeekFrom::Start(section.file_offset))?;
        let section_no = section.info as u16;

        let rel_count = section.size as usize / size_of::<ElfRelaInner>();
        log::debug!(
            "Reading {} relocations (total size: {}) from table at {:08X}",
            rel_count,
            section.size,
            section.file_offset
        );

        let mut relocs = Vec::new();
        for _ in 0..rel_count {
            let rel = ElfRela::from_reader(self.reader, self.header.unwrap().endianness)?;
            let rel_type = rel.rel_type();
            let rel = ParsedRelocation {
                offset: rel.offset(),
                addend: rel.addend(),
                symbol_index: rel.sym_index(),
                section_index: section_no,
                relocation_type: match rel_type {
                    ElfRela::R_X86_64_NONE => RelocationType::None,
                    ElfRela::R_X86_64_64 => RelocationType::Direct64,
                    ElfRela::R_X86_64_PC32 => RelocationType::Relative32,
                    ElfRela::R_X86_64_PLT32 => RelocationType::ProcedureRelatve32,
                    _ => {
                        panic!(
                            "unsupported relocation type: {} for symbol_index: {}",
                            rel.rel_type(),
                            rel.sym_index()
                        );
                    }
                },
            };

            relocs.push(rel);
        }

        Ok(relocs)
    }

    pub(crate) fn load_symbol_table(
        &mut self,
        section: &ParsedInputSection,
    ) -> Result<(), ParseObjectError> {
        let header = self.header.ok_or(ParseObjectError::HeaderNotParsed)?;
        self.symbol_table = Some(ElfSymbolTable::new(section.file_offset, header.endianness)?);

        Ok(())
    }

    pub(crate) fn read_symbol(
        &mut self,
        symbol_table_sction: &ParsedInputSection,
        string_table_sction: &ParsedInputSection,
        index: u32,
    ) -> Result<Option<ParsedSymbol>, ParseObjectError> {
        // if index exceeds symbol count, return None, it's not an error
        // because this API doesn't expose symbol count to caller and they rely on
        // this mechaism (encountering None) to stop reading
        // load symbol table if not already loaded
        let count = symbol_table_sction.size / ElfSymbolTable::entry_size();
        if index + 1 > count as u32 {
            return Ok(None);
        }

        if self.symbol_table.is_none() {
            self.load_symbol_table(symbol_table_sction)?;
        }
        let symbol_table = self.symbol_table.as_ref().unwrap();

        // load symbol names string table if not already loaded
        if self.symbol_string_table.is_none() {
            self.symbol_string_table.replace(ElfStringTable::new(string_table_sction.file_offset));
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

        let section_index = symbol.sh_index();

        Ok(Some(ParsedSymbol {
            index,
            name,
            symbol_type,
            value: 0,
            alignment: 0,
            size: 0,
            section_index,
            flags,
        }))
    }

    pub(crate) fn read_headers(&mut self) -> Result<ObjectHeader, ParseObjectError> {
        let elf_header = ElfHeader::from_reader(&mut self.reader)?;

        if !elf_header.is_magic_valid() {
            return Err(ParseObjectError::InvalidMagic(elf_header.magic()));
        }

        if !elf_header.is_reloctable() {
            return Err(ParseObjectError::FileNotRelocatable);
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
