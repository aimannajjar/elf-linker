mod error;
mod parser;
mod relocation;
mod section;
mod section_table;
mod symbol;

use std::collections::HashSet;
use std::{cmp::Ordering, fmt::Display, fs::File, io, path::Path, rc::Rc};

use indexmap::IndexMap;

use crate::library::Library;
use crate::object::error::{LinkedObjectError, RelocatableObjectError};
use crate::object::parser::ObjectParser;
use crate::object::section_table::{MergedSectionTable, SectionTable};
use crate::object::symbol::SymbolError;
pub(crate) use relocation::Relocation;
pub(crate) use section::{Section, SectionFlags};
pub(crate) use symbol::{Symbol, SymbolFlags};

/// RelocatableObjectFile represent partial object file typically parsed from input file
#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct RelocatableObjectFile {
    pub(crate) sections: Vec<Rc<Section>>,
    pub(crate) symbols: Vec<Rc<Symbol>>,
    pub(crate) relocations: Vec<Rc<Relocation>>,
}

/// A handle to an open object file, this can be obtained by calling
/// [RelocatableObjectFile::open()]
/// Provides parsing API
pub(crate) struct OpenObjectFile {
    parser: ObjectParser,
}

/// LinkedObjectFile represent an object composed of one or more relocatable object files
pub struct LinkedObjectFile {
    // At a given point you can only have either section table or merge
    // typically during linkage you build up the section table
    // and once that is done, you merged them into merged section table
    pub(crate) section_table: Option<SectionTable>,
    pub(crate) merged_section_table: Option<MergedSectionTable>,

    pub(crate) symbol_table: IndexMap<String, Rc<Symbol>>,
    pub(crate) undefined_symbols: HashSet<String>,
}

// -------------- RelocatableObjectFile Impl -------------------

impl RelocatableObjectFile {
    pub fn open(filename: &Path) -> Result<OpenObjectFile, ObjectFileError> {
        let file = File::open(filename)?;
        let parser = ObjectParser::new(file);
        Ok(OpenObjectFile { parser })
    }
}

impl Display for RelocatableObjectFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RELOCATABLE OBJECT:\n")?;
        write!(f, "* Sections:\n")?;
        for s in self.sections.iter() {
            write!(f, "{}\n", *s)?;
        }

        write!(f, "* Symbol Table:\n")?;
        for sym in &self.symbols {
            write!(f, "{}\n", sym)?;
        }
        Ok(())
    }
}

// -------------- OpenObjectFile Impl -------------------
#[derive(Debug, thiserror::Error)]
pub enum ObjectFileError {
    #[error("Could not open file")]
    OpenError(#[from] io::Error),
}

impl OpenObjectFile {
    pub fn parse(mut self) -> Result<RelocatableObjectFile, RelocatableObjectError> {
        let header = self.parser.read_header()?;

        let sections: Vec<Rc<Section>> = (0..header.n_sections)
            .map(|_| self.parser.read_section())
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|s| Rc::new(s))
            .collect();

        let symbols = (0..header.n_symbols)
            .map(|_| self.parser.read_symbol())
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|s| {
                if !s.is_undefined() && !s.is_common() {
                    let section = sections
                        .get(s.section_no())
                        .ok_or(RelocatableObjectError::InvalidSectionNumber)?
                        .clone();
                    let section_size = section.size();

                    let min_size = s.size() + s.value();
                    if min_size > section_size {
                        return Err(RelocatableObjectError::SectionSizeInsufficient(
                            s.section_no(),
                        ));
                    }

                    s.set_section(section);
                }

                Ok(Rc::new(s))
            })
            .collect::<Result<Vec<Rc<_>>, RelocatableObjectError>>()?;

        let relocations = (0..header.n_relocations)
            .map(|_| self.parser.read_relocation())
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|s| Rc::new(s))
            .collect();

        Ok(RelocatableObjectFile {
            sections,
            symbols,
            relocations,
        })
    }
}

// -------------- LinkedObjectFile Impl -------------------

impl LinkedObjectFile {
    pub(crate) fn empty() -> Self {
        LinkedObjectFile {
            section_table: Some(SectionTable::empty()),
            merged_section_table: None,
            symbol_table: IndexMap::new(),
            undefined_symbols: HashSet::new(),
        }
    }

    pub(crate) fn merge_sections(&mut self) -> Result<(), LinkedObjectError> {
        let section_table = self
            .section_table
            .take()
            .ok_or(LinkedObjectError::AlreadyMerged)?;

        self.merged_section_table.replace(section_table.merge());
        Ok(())
    }

    pub(crate) fn add_section(
        &mut self,
        input_section: Rc<Section>,
    ) -> Result<(), LinkedObjectError> {
        let section_table = self
            .section_table
            .as_mut()
            .ok_or(LinkedObjectError::AddAfterMerge)?;

        section_table.insert(input_section);

        Ok(())
    }

    pub(crate) fn add_input_object(
        &mut self,
        input_object: &RelocatableObjectFile,
    ) -> Result<(), LinkedObjectError> {
        let section_table = self
            .section_table
            .as_mut()
            .ok_or(LinkedObjectError::AddAfterMerge)?;

        for section in input_object.sections.iter() {
            section_table.insert(section.clone())
        }

        // add symbols to our table
        for symbol in &input_object.symbols {
            let mut copied = symbol.clone();

            // Handle duplicates (only allowed for COMMON symobls)
            if let Some(prev) = self.symbol_table.get(&symbol.name()) {
                // if both previously seen symbol and this one are non-common
                // throw an error
                if !symbol.is_common() && !prev.is_common() {
                    return Err(LinkedObjectError::MultipleSymbolDefinitions(
                        symbol.name().clone(),
                    ));
                } else if symbol.is_defined() || prev.is_defined() {
                    // if one of them is defined,  the defined one wins
                    let defined = match prev.is_defined() {
                        true => prev,
                        false => symbol,
                    };
                    copied = (*defined).clone();
                } else {
                    // if both are undefined, we pick the larger one
                    let bigger = match symbol.size().cmp(&prev.size()) {
                        Ordering::Greater => symbol,
                        _ => prev,
                    };
                    copied = (*bigger).clone();
                }
            }

            self.symbol_table.insert(copied.name(), copied.clone());
            if copied.is_undefined() {
                self.undefined_symbols.insert(copied.name());
            }
        }

        Ok(())
    }

    /// Load library if it is useful, i.e. if it defines any of our undefined symobls
    pub(crate) fn load_library(&mut self, library: &Library) -> Result<(), LinkedObjectError> {
        let found_symbols: Vec<_> = self
            .undefined_symbols
            .extract_if(|sym| {
                println!("Does library contain {} ??? ", sym);
                library.symbol_index().contains_key(sym)
            })
            .collect();

        log::debug!("found the following symbols we need in library: {:?}", found_symbols);

        // we're just getting the offsets of library members that define symbols we found above
        // the scary chain only removes duplicates and unwraps Option<_> :)
        // deduplication is done by grabbing the first member that defines a symbol, which is a
        // typical linker behavior
        let object_offsets: Vec<_> = found_symbols
            .into_iter()
            .map(|sym| library.symbol_index().get(&sym))
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .into_iter()
            .map(|offset_list| offset_list.get(0).cloned())
            .into_iter()
            .flatten()
            .collect();

        for offset in object_offsets.into_iter() {
            self.add_input_object(&*library.get_object_at(offset)?)?;
        }

        Ok(())
    }

    /// Scans sections and assign aligned addresses
    pub(crate) fn allocate_storage(&mut self, alignment: usize) -> Result<(), LinkedObjectError> {
        let section_table = self
            .merged_section_table
            .as_mut()
            .ok_or(LinkedObjectError::AllocateBeforeMerge)?;

        let mut acc = 0;
        for (_name, section) in section_table.sections.iter_mut() {
            acc = section.set_address_aligned(acc, alignment);
            let mut inner_acc = acc;
            for sec in section.inner_sections.iter_mut() {
                sec.set_address(inner_acc);
                log::debug!(
                    "setting inner section addr {} to {}",
                    sec.name(),
                    sec.address()
                );
                inner_acc += sec.size();
            }
            log::debug!("acc now {}", acc);
            acc += section.size();
        }

        Ok(())
    }

    /// Goes through symbols in symbol table and resolve section_no to Sectoin reference
    /// And then resolves their values (loc)
    pub(crate) fn resolve_symbol_values(&mut self) -> Result<(), LinkedObjectError> {
        for sym in self.symbol_table.values() {
            sym.resolve_value()
                .map_err(|e| LinkedObjectError::SymbolResolveError(e))?;
        }

        Ok(())
    }
}

impl std::fmt::Display for LinkedObjectFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[LINKED OBJECT]\n")?;

        if let Some(section_table) = &self.section_table {
            write!(f, "* Unmerged Sections:\n")?;
            write!(f, "{}", section_table)?;
        }
        if let Some(section_table) = &self.merged_section_table {
            write!(f, "* Merged Sections:\n")?;
            write!(f, "{}", section_table)?;
        }

        write!(f, "* Symbol Table:\n")?;
        for sym in self.symbol_table.values() {
            write!(f, "{}\n", sym)?;
        }

        Ok(())
    }
}
