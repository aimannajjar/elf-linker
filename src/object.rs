pub(crate) mod error;
pub(crate) mod parser;
mod relocation;
mod section;
mod section_table;
mod symbol;

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::sync::LazyLock;
use std::{cmp::Ordering, fmt::Display, fs::File, path::Path, rc::Rc};

use indexmap::IndexMap;

use crate::library::Library;
use crate::object::error::{LoadableObjectError, RelocatableObjectError};
use crate::object::parser::ElfObjectParser;
use crate::object::section_table::{MergedSectionTable, SectionTable};
use crate::object::symbol::SymbolType;
pub(crate) use relocation::Relocation;
pub(crate) use section::{Section, SectionFlags, SectionType};
pub(crate) use symbol::{Symbol, SymbolDefFlags};

/// RelocatableObjectFile represent partial object file typically parsed from input file
#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct RelocatableObject {
    pub(crate) sections: Vec<Rc<Section>>,
    pub(crate) symbols: Vec<Rc<Symbol>>,
    pub(crate) relocations: Vec<Rc<Relocation>>,
}

/// LoadableObject represent an object composed of one or more linked relocatable object files
pub struct LoadableObject {
    // At a given point you can only have either section table or merge
    // typically during linkage you build up the section table
    // and once that is done, you merged them into merged section table
    pub(crate) section_table: Option<SectionTable>,
    pub(crate) merged_section_table: Option<MergedSectionTable>,

    pub(crate) symbol_table: IndexMap<String, Rc<Symbol>>,
    pub(crate) undefined_symbols: HashSet<String>,
}

// -------------- RelocatableObjectFile Impl -------------------

impl RelocatableObject {
    pub fn from_path(filename: &Path) -> Result<Self, RelocatableObjectError> {
        Self::parse(&mut BufReader::new(File::open(filename)?))
    }

    pub fn from_buffer_offset(
        reader: &mut BufReader<File>,
        offset: u64,
    ) -> Result<Self, RelocatableObjectError> {
        // TODO: switch to bytes
        // reader.seek(SeekFrom::Start(offset));
        reader.seek(SeekFrom::Start(0))?;
        let mut _sink = String::new();
        for _ in 0..offset {
            reader.read_line(&mut _sink)?;
        }
        Self::parse(reader)
    }

    fn parse(reader: &mut BufReader<File>) -> Result<RelocatableObject, RelocatableObjectError> {
        let mut parser = ElfObjectParser::new(reader);
        let header = parser.read_headers()?;

        let mut symtab_section = None;
        let mut strtab_section = None;
        let sections: Vec<Rc<Section>> = (0..header.section_count)
            .map(|i| parser.read_section(i as u16))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|section| {
                let section = Rc::new(section);
                if section.section_type() == SectionType::SymbolTable {
                    symtab_section = Some(section.clone())
                } else if section.section_type() == SectionType::SymbolStringTable {
                    strtab_section = Some(section.clone())
                }
                section
            })
            .collect();

        // find symbol table
        if symtab_section.is_none() || strtab_section.is_none() {
            return Err(RelocatableObjectError::SymbolTableNotFound);
        }

        let symtab_section = symtab_section.unwrap();
        let strtab_section = strtab_section.unwrap();

        let mut i = 0;
        let mut symbols = Vec::new();
        while let Some(symbol) = parser.read_symbol(&symtab_section, &strtab_section, i)? {
            // resolve section index into Section
            if !symbol.in_special_section() {
                let section = sections.get(symbol.section_index()).ok_or_else(|| {
                    RelocatableObjectError::SymbolSectionReesolveError(
                        symbol.name(),
                        symbol.section_index(),
                    )
                })?;
                symbol.set_section(section.clone());

                if symbol.symbol_type() == SymbolType::Section {
                    symbol.set_name(section.name())
                }
            }

            symbols.push(Rc::new(symbol));
            i += 1;
        }
        // .map(|i| parser.read_symbol(&symtab_section, &strtab_section, i))
        // .collect::<Result<Vec<_>, _>>()?
        // .into_iter()
        // .map(|s| {
        //     if !s.is_undefined() && !s.is_common() {
        //         let section = sections
        //             .get(s.section_no())
        //             .ok_or(RelocatableObjectError::InvalidSectionNumber)?
        //             .clone();
        //         let section_size = section.size();
        //
        //         let min_size = s.size() + s.value();
        //         if min_size > section_size {
        //             return Err(RelocatableObjectError::SectionSizeInsufficient(
        //                 s.section_no(),
        //             ));
        //         }
        //
        //         s.set_section(section);
        //     }
        //
        //     Ok(Rc::new(s))
        // })
        // .collect::<Result<Vec<Rc<_>>, RelocatableObjectError>>()?;
        //
        // let relocations = (0..header.n_relocations)
        //     .map(|_| parser.read_relocation())
        //     .collect::<Result<Vec<_>, _>>()?
        //     .into_iter()
        //     .map(|s| Rc::new(s))
        //     .collect();

        Ok(RelocatableObject {
            sections,
            symbols,
            relocations: Vec::new(),
            // symbols,
            // relocations,
        })
    }
}

impl Display for RelocatableObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RELOCATABLE OBJECT [{:p}]\n", self)?;
        write!(f, "\n{:^80}\n", "SECTIONS\n")?;
        write!(f, "{}\n", Section::display_header())?;
        for s in self.sections.iter() {
            write!(f, "{}\n", *s)?;
        }

        write!(f, "\n{:^80}\n", "SYMBOL TABLE\n")?;
        write!(f, "{}\n", Symbol::display_header())?;
        for sym in &self.symbols {
            write!(f, "{}\n", sym)?;
        }
        Ok(())
    }
}

// -------------- LoadableObject Impl -------------------
impl LoadableObject {
    const SKIP_SECTIONS: LazyLock<HashSet<&str>> = LazyLock::new(|| {
        let mut set = HashSet::new();
        set.insert("_GLOBAL_OFFSET_TABLE_");
        set
    });

    pub(crate) fn empty() -> Self {
        LoadableObject {
            section_table: Some(SectionTable::empty()),
            merged_section_table: None,
            symbol_table: IndexMap::new(),
            undefined_symbols: HashSet::new(),
        }
    }

    // This function must be called after all sections have already been added
    // via [LoadableObject::add_section] method. This will set `section_table`
    // field to None, and set `merged_section_table` to flattened merged table
    // of all section with same name
    pub(crate) fn merge_sections(&mut self) -> Result<(), LoadableObjectError> {
        let section_table = self
            .section_table
            .take()
            .ok_or(LoadableObjectError::AlreadyMerged)?;

        self.merged_section_table.replace(section_table.merge()?);
        Ok(())
    }

    pub(crate) fn add_section(
        &mut self,
        input_section: Rc<Section>,
    ) -> Result<(), LoadableObjectError> {
        let section_table = self
            .section_table
            .as_mut()
            .ok_or(LoadableObjectError::AddAfterMerge)?;

        section_table.insert(input_section);

        Ok(())
    }

    pub(crate) fn add_input_object(
        &mut self,
        input_object: &RelocatableObject,
    ) -> Result<(), LoadableObjectError> {
        let section_table = self
            .section_table
            .as_mut()
            .ok_or(LoadableObjectError::AddAfterMerge)?;

        for section in input_object.sections.iter() {
            if !Self::SKIP_SECTIONS.contains(section.name().as_str()) {
                section_table.insert(section.clone())
            }
        }

        // add symbols to our table
        // we skip first symbol because it's special undefined symbol
        for symbol in &input_object.symbols[0..] {
            let mut copied = symbol.clone();

            // Handle duplicates
            if let Some(prev) = self.symbol_table.get(&symbol.name()) {
                copied = Self::resolve_duplicates(prev.clone(), symbol.clone())?;
            }

            self.symbol_table.insert(copied.name(), copied.clone());
            if copied.is_undefined() {
                self.undefined_symbols.insert(copied.name());
            }
        }

        Ok(())
    }

    /// Load library objects that are useful, i.e. if it defines any of our undefined symobls
    pub(crate) fn use_library(&mut self, library: &mut Library) -> Result<(), LoadableObjectError> {
        let found_symbols: Vec<_> = self
            .undefined_symbols
            .extract_if(|sym| library.symbol_index.contains_key(sym))
            .collect();

        log::debug!(
            "found the following symbols we need in library: {:?}",
            found_symbols
        );

        // we're just getting the offsets of library members that define symbols we found above
        // the scary chain only removes duplicates and unwraps Option<_> :)
        // deduplication is done by grabbing the first member that defines a symbol, which is a
        // typical linker behavior
        let object_offsets: Vec<_> = found_symbols
            .into_iter()
            .map(|sym| library.symbol_index.get(&sym))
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
    pub(crate) fn allocate_storage(&mut self, alignment: u64) -> Result<(), LoadableObjectError> {
        let section_table = self
            .merged_section_table
            .as_mut()
            .ok_or(LoadableObjectError::AllocateBeforeMerge)?;

        let mut acc = 0;
        for (_name, section) in section_table.sections.iter_mut() {
            acc = section.set_address_aligned(acc, alignment);
            let mut inner_acc = acc;
            for sec in section.inner_sections.iter_mut() {
                sec.set_address(inner_acc);
                log::trace!(
                    "setting inner section addr {} to {}",
                    sec.name(),
                    sec.address()
                );
                inner_acc += sec.size();
            }
            log::trace!("counter now {}", acc);
            acc += section.size();
        }

        Ok(())
    }

    /// Goes through symbols in symbol table and resolve section_no to Section reference
    /// And then resolves their values (loc)
    pub(crate) fn resolve_symbol_values(&mut self) -> Result<(), LoadableObjectError> {
        for sym in self.symbol_table.values() {
            if sym.is_defined() {
                sym.resolve_value()
                    .map_err(|e| LoadableObjectError::SymbolResolveError(e))?;
            } else {
                log::debug!("won't resolve '{}' as it is still undefined", sym.name());
            }
        }

        Ok(())
    }

    fn resolve_duplicates(
        first: Rc<Symbol>,
        second: Rc<Symbol>,
    ) -> Result<Rc<Symbol>, LoadableObjectError> {
        type ResolutionFn = fn(Rc<Symbol>, Rc<Symbol>) -> Result<Rc<Symbol>, LoadableObjectError>;
        static VTABLE: LazyLock<HashMap<SymbolDefFlags, ResolutionFn>> = LazyLock::new(|| {
            let mut map = HashMap::new();

            assert!(
                map.insert(
                    SymbolDefFlags::COMMON | SymbolDefFlags::COMMON,
                    LoadableObject::resolve_two_commons as ResolutionFn,
                )
                .is_none()
            );

            assert!(
                map.insert(
                    SymbolDefFlags::COMMON | SymbolDefFlags::UNDEFINED,
                    LoadableObject::resolve_using_common as ResolutionFn,
                )
                .is_none()
            );

            assert!(
                map.insert(
                    SymbolDefFlags::DEFINED | SymbolDefFlags::UNDEFINED,
                    LoadableObject::resolve_using_defined as ResolutionFn,
                )
                .is_none()
            );

            assert!(
                map.insert(
                    SymbolDefFlags::UNDEFINED | SymbolDefFlags::UNDEFINED,
                    LoadableObject::resolve_two_undefined as ResolutionFn,
                )
                .is_none()
            );

            assert!(
                map.insert(
                    SymbolDefFlags::DEFINED | SymbolDefFlags::DEFINED,
                    LoadableObject::resolve_two_defined as ResolutionFn,
                )
                .is_none()
            );

            assert!(
                map.insert(
                    SymbolDefFlags::DEFINED | SymbolDefFlags::COMMON,
                    LoadableObject::resolve_using_defined as ResolutionFn,
                )
                .is_none()
            );

            map
        });

        let combined = first.flags() | second.flags();
        let resolver = VTABLE
            .get(&combined)
            .ok_or_else(|| LoadableObjectError::ResolverUndefined(first.flags(), second.flags()))?;
        Ok(resolver(first, second)?)
    }

    fn resolve_two_commons(
        first: Rc<Symbol>,
        second: Rc<Symbol>,
    ) -> Result<Rc<Symbol>, LoadableObjectError> {
        assert!(first.is_common() && second.is_common());

        // if both are common, we pick the larger one
        let bigger = match first.size().cmp(&second.size()) {
            Ordering::Greater => first,
            _ => second,
        };
        Ok(bigger)
    }

    fn resolve_two_undefined(
        first: Rc<Symbol>,
        second: Rc<Symbol>,
    ) -> Result<Rc<Symbol>, LoadableObjectError> {
        assert!(first.is_undefined() && second.is_undefined());
        Ok(first)
    }

    fn resolve_two_defined(
        first: Rc<Symbol>,
        second: Rc<Symbol>,
    ) -> Result<Rc<Symbol>, LoadableObjectError> {
        assert!(first.is_defined() && second.is_defined());
        Err(LoadableObjectError::MultipleSymbolDefinitions(first.name()))
    }

    fn resolve_using_defined(
        first: Rc<Symbol>,
        second: Rc<Symbol>,
    ) -> Result<Rc<Symbol>, LoadableObjectError> {
        assert!(first.is_defined() != second.is_defined());
        if first.is_defined() {
            Ok(first)
        } else {
            Ok(second)
        }
    }

    fn resolve_using_common(
        first: Rc<Symbol>,
        second: Rc<Symbol>,
    ) -> Result<Rc<Symbol>, LoadableObjectError> {
        assert!(first.is_common() != second.is_common());
        if first.is_common() {
            Ok(first)
        } else {
            Ok(second)
        }
    }
}

impl std::fmt::Display for LoadableObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[LINKED OBJECT]\n")?;

        if let Some(section_table) = &self.section_table {
            write!(f, "* Unmerged Sections:\n")?;
            write!(f, "{}\n", Section::display_header())?;
            write!(f, "{}", section_table)?;
        }
        if let Some(section_table) = &self.merged_section_table {
            write!(f, "* Merged Sections:\n")?;
            write!(f, "{}\n", Section::display_header())?;
            write!(f, "{}", section_table)?;
        }

        write!(f, "* Symbol Table:\n")?;
        write!(f, "{}\n", Symbol::display_header())?;
        for sym in self.symbol_table.values() {
            write!(f, "{}\n", sym)?;
        }

        Ok(())
    }
}
