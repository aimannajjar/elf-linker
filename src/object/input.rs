use std::io::BufReader;
use std::{fmt::Display, fs::File};

use indexmap::IndexMap;

pub(crate) use super::relocation::ParsedRelocation;
pub(crate) use super::section::{ParsedInputSection, SectionType};
pub(crate) use super::symbol::ParsedSymbol;
use crate::object::error::ParseObjectError;
use crate::object::parser::ElfObjectParser;
use crate::object::symbol::SymbolType;

#[allow(dead_code)]
#[derive(Debug, Default)]
pub(crate) struct ParsedInputObject {
    pub(crate) sections: Vec<ParsedInputSection>,
    pub(crate) symbols: Vec<ParsedSymbol>,
    pub(crate) relocations: IndexMap<u16, Vec<ParsedRelocation>>, /* maps section_no to its relocations */
}

// -------------- RelocatableObjectFile Impl -------------------
impl ParsedInputObject {
    /// Given a BufReader, ingest an ELF object and parse it into ParsedInputObject
    pub(crate) fn from_reader(
        objname: String,
        reader: &mut BufReader<File>,
    ) -> Result<ParsedInputObject, ParseObjectError> {
        let mut parser = ElfObjectParser::new(reader);
        let header = parser.read_headers()?;

        let mut symtab_section = None;
        let mut strtab_section = None;
        let mut rela_sections = Vec::new();

        let mut sections = Vec::new();

        for i in 0..header.section_count {
            let section = parser.read_section(i as u16)?;
            if section.section_type == SectionType::SymbolTable {
                symtab_section = Some(section.section_no);
            } else if section.section_type == SectionType::SymbolStringTable {
                strtab_section = Some(section.section_no)
            } else if section.section_type == SectionType::RelocationWithAddend {
                rela_sections.push(section.section_no);
            }
            sections.push(section);
        }

        if symtab_section.is_none() || strtab_section.is_none() {
            return Err(ParseObjectError::SymbolTableNotFound);
        }

        let symtab_section = symtab_section.unwrap() as usize;
        let strtab_section = strtab_section.unwrap() as usize;

        let mut i = 0;
        let mut symbols = Vec::new();
        while let Some(mut symbol) =
            parser.read_symbol(&sections[symtab_section], &sections[strtab_section], i)?
        {
            // resolve section index into Section
            if !symbol.in_special_section() {
                let section = sections.get(symbol.section_index).ok_or_else(|| {
                    ParseObjectError::SymbolSectionResolveError(
                        symbol.name.clone(),
                        symbol.section_index,
                    )
                })?;

                if symbol.symbol_type == SymbolType::Section {
                    symbol.name = section.name.clone();
                }
            }

            symbols.push(symbol);
            i += 1;
        }

        // parse relocation tables
        let mut relocations: IndexMap<u16, Vec<ParsedRelocation>> = IndexMap::new();
        for rel_tbl in rela_sections {
            for rel in parser.read_relocation_table(&sections[rel_tbl as usize])? {
                relocations.entry(rel.section_no).or_default().push(rel);
            }
        }

        Ok(ParsedInputObject {
            sections,
            symbols,
            relocations,
        })
    }
}

// impl Display for InputObject {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         write!(f, "RELOCATABLE OBJECT [{:p}]\n", self)?;
//         write!(f, "\n{:^80}\n", "SECTIONS\n")?;
//         write!(f, "{}\n", ParsedInputSection::display_header())?;
//         for s in self.inner.borrow().sections.iter() {
//             write!(f, "{}\n", *s)?;
//         }
//
//         write!(f, "\n{:^80}\n", "SYMBOL TABLE\n")?;
//         write!(f, "{}\n", Symbol::display_header())?;
//         for sym in &self.inner.borrow().symbols {
//             write!(f, "{}\n", sym)?;
//         }
//
//         write!(f, "\n{:^80}\n", "RELOCATION ENTRIES\n")?;
//         write!(f, "{}\n", ParsedRelocation::display_header())?;
//         for rel_tbl in self.inner.borrow().relocations.values() {
//             for rel in rel_tbl {
//                 write!(f, "{}\n", rel)?;
//             }
//         }
//         Ok(())
//     }
// }
