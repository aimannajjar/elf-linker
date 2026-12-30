pub(crate) use super::relocation::ParsedRelocation;
pub(crate) use super::section::{ParsedInputSection, SectionType};
pub(crate) use super::symbol::ParsedSymbol;
use crate::parsed::error::ParseObjectError;
use crate::parsed::parser::ElfObjectParser;
use crate::parsed::symbol::SymbolType;
use crate::types::ObjectReader;

#[derive(Debug)]
pub(crate) struct ParsedInputObject {
    pub(crate) source: Box<dyn ObjectReader>,
    pub(crate) sections: Vec<ParsedInputSection>,
    pub(crate) symbols: Vec<ParsedSymbol>,
    pub(crate) relocations: Vec<ParsedRelocation>,
}

// -------------- RelocatableObjectFile Impl -------------------
impl ParsedInputObject {
    /// Given a BufReader, ingest an ELF object and parse it into ParsedInputObject
    pub(crate) fn from_reader(
        mut reader: impl ObjectReader + 'static,
    ) -> Result<ParsedInputObject, ParseObjectError> {
        let mut parser = ElfObjectParser::new(&mut reader);
        let header = parser.read_headers()?;

        let mut symtab_section = None;
        let mut strtab_section = None;
        let mut rela_sections = Vec::new();

        let mut sections = Vec::new();

        for i in 0..header.section_count {
            let section = parser.read_section(i as u16)?;
            if section.section_type == SectionType::SymbolTable {
                symtab_section = Some(section.index);
            } else if section.section_type == SectionType::SymbolStringTable {
                strtab_section = Some(section.index)
            } else if section.section_type == SectionType::RelocationWithAddend {
                rela_sections.push(section.index);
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
                let section = sections.get(symbol.section_index as usize).ok_or_else(|| {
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
        let mut relocations = Vec::new();
        for rel_tbl in rela_sections {
            relocations.extend(parser.read_relocation_table(&sections[rel_tbl as usize])?);
        }

        Ok(ParsedInputObject { source: Box::new(reader), sections, symbols, relocations })
    }
}
