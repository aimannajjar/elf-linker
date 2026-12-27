use std::cell::RefCell;
use std::io::{BufReader, Seek, SeekFrom};
use std::{fmt::Display, fs::File, path::Path, rc::Rc};

use indexmap::IndexMap;

pub(crate) use super::relocation::Relocation;
pub(crate) use super::section::{InputSection, SectionType};
pub(crate) use super::symbol::Symbol;
use crate::object::error::RelocatableObjectError;
use crate::object::parser::ElfObjectParser;
use crate::object::symbol::SymbolType;

/// RelocatableObjectFile represent partial object file typically parsed from input file
#[derive(Debug, Default)]
#[allow(dead_code)]
pub(crate) struct RelocatableObject {
    pub(crate) name: String,
    pub(super) inner: RefCell<RelocatableObjectInner>,
}

#[allow(dead_code)]
#[derive(Debug, Default)]
pub(crate) struct RelocatableObjectInner {
    pub(crate) reader: Option<BufReader<File>>,
    pub(crate) sections: Vec<Rc<InputSection>>,
    pub(crate) symbols: Vec<Rc<Symbol>>,
    pub(crate) relocations: IndexMap<u16, Vec<Relocation>>, /* maps sectio_no to its relocations */
}

// -------------- RelocatableObjectFile Impl -------------------
impl RelocatableObject {
    fn empty(name: String) -> Self {
        let mut obj = RelocatableObject::default();
        obj.name = name;
        obj
    }

    pub fn from_path(filename: &Path) -> Result<Rc<Self>, RelocatableObjectError> {
        Self::parse(
            filename.to_string_lossy().into(),
            BufReader::new(File::open(filename)?),
        )
    }

    pub fn from_offset(
        objname: String,
        mut reader: BufReader<File>,
        offset: u64,
    ) -> Result<Rc<Self>, RelocatableObjectError> {
        reader.seek(SeekFrom::Start(offset))?;
        todo!()
        // Self::parse(objname, reader)
    }

    fn parse(
        objname: String,
        mut reader: BufReader<File>,
    ) -> Result<Rc<RelocatableObject>, RelocatableObjectError> {
        let mut parser = ElfObjectParser::new(&mut reader);
        let header = parser.read_headers()?;

        let obj = Rc::new(RelocatableObject::empty(objname));
        let mut inner = obj.inner.borrow_mut();
        let mut symtab_section = None;
        let mut strtab_section = None;
        let mut rela_sections = Vec::new();
        for i in 0..header.section_count {
            let section = Rc::new(parser.read_section(i as u16)?);

            // find symbol and string tables
            if section.section_type() == SectionType::SymbolTable {
                symtab_section = Some(section.clone())
            } else if section.section_type() == SectionType::SymbolStringTable {
                strtab_section = Some(section.clone())
            } else if section.section_type() == SectionType::RelocationWithAddend {
                rela_sections.push(section.clone());
            }
            section.set_source(Rc::downgrade(&obj));
            inner.sections.push(section);
        }

        if symtab_section.is_none() || strtab_section.is_none() {
            return Err(RelocatableObjectError::SymbolTableNotFound);
        }

        let symtab_section = symtab_section.unwrap();
        let strtab_section = strtab_section.unwrap();

        let mut i = 0;
        while let Some(symbol) = parser.read_symbol(&symtab_section, &strtab_section, i)? {
            // resolve section index into Section
            if !symbol.in_special_section() {
                let section = inner.sections.get(symbol.section_index()).ok_or_else(|| {
                    RelocatableObjectError::SymbolSectionResolveError(
                        symbol.name(),
                        symbol.section_index(),
                    )
                })?;
                symbol.set_section(section.clone());

                if symbol.symbol_type() == SymbolType::Section {
                    symbol.set_name(section.name())
                }
            }

            inner.symbols.push(Rc::new(symbol));
            i += 1;
        }

        // parse relocation tables
        let mut relocations: IndexMap<u16, Vec<Relocation>> = IndexMap::new();
        for rel_tbl in rela_sections {
            for mut rel in parser.read_relocation_table(rel_tbl)? {
                // resolve section index into Section
                let section = inner.sections.get(rel.section_no as usize).ok_or_else(|| {
                    RelocatableObjectError::RelocationSectionResolveError(
                        rel.offset,
                        rel.section_no,
                    )
                })?;
                rel.section = Some(section.clone());

                // resolve symbol index into a symbol
                let symbol = inner.symbols.get(rel.symbol_no as usize).ok_or_else(|| {
                    RelocatableObjectError::RelocationSectionResolveError(
                        rel.offset,
                        rel.section_no,
                    )
                })?;
                rel.symbol = Some(symbol.clone());
                relocations.entry(rel.section_no).or_default().push(rel);
            }
        }

        // TODO: need to refactor into cleaner designer
        inner.reader = Some(reader);
        inner.relocations = relocations;

        Ok(obj.clone())
    }
}

impl Display for RelocatableObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RELOCATABLE OBJECT [{:p}]\n", self)?;
        write!(f, "\n{:^80}\n", "SECTIONS\n")?;
        write!(f, "{}\n", InputSection::display_header())?;
        for s in self.inner.borrow().sections.iter() {
            write!(f, "{}\n", *s)?;
        }

        write!(f, "\n{:^80}\n", "SYMBOL TABLE\n")?;
        write!(f, "{}\n", Symbol::display_header())?;
        for sym in &self.inner.borrow().symbols {
            write!(f, "{}\n", sym)?;
        }

        write!(f, "\n{:^80}\n", "RELOCATION ENTRIES\n")?;
        write!(f, "{}\n", Relocation::display_header())?;
        for rel_tbl in self.inner.borrow().relocations.values() {
            for rel in rel_tbl {
                write!(f, "{}\n", rel)?;
            }
        }
        Ok(())
    }
}
