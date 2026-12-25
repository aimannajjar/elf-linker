use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufWriter, Cursor, Write};
use std::path::PathBuf;
use std::sync::LazyLock;
use std::{cmp::Ordering, rc::Rc};

use indexmap::IndexMap;

use crate::library::Library;
use crate::object::RelocatableObject;
use crate::object::error::LoadableObjectError;
use crate::object::section::{OutputSection, Section};
use crate::object::segment::Segment;
use crate::object::serializer::FileHeaderBuilder;
use crate::object::symbol::{Symbol, SymbolCell, SymbolDefFlags, SymbolType};
use crate::script::{BuildStep, Expression, InputRule, Location, Script, SectionDefinition};
use crate::utils::Endianness;
use crate::{elf, utils};

/// LoadableObject represent an object composed of one or more linked relocatable object files
pub struct LoadableObject {
    location_counter: u64,

    // At a given point you can only have either section table or merge
    // typically during linkage you build up the section table
    // and once that is done, you merged them into merged section table
    pub(crate) input_sections: Vec<Rc<Section>>,
    pub(crate) output_sections: Vec<OutputSection>,
    pub(crate) segments: IndexMap<String, Segment>,

    pub(crate) symbol_table: IndexMap<String, Rc<Symbol>>,
    pub(crate) undefined_symbols: HashSet<String>,

    objects: Vec<Rc<RelocatableObject>>, // this will keep source objects reference
                                         // alive until we're ready to
                                         // write out linked object
}

static SKIP_SECTIONS: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    let mut set = HashSet::new();
    set.insert("_GLOBAL_OFFSET_TABLE_");
    set
});

// -------------- LoadableObject Impl -------------------
#[allow(dead_code)]
impl LoadableObject {
    const HEADER_SIZE: u64 = size_of::<elf::header::ElfHeader>() as u64 + 54;

    pub(crate) fn empty() -> Self {
        LoadableObject {
            input_sections: Vec::new(),
            output_sections: Vec::new(),
            segments: IndexMap::new(),
            symbol_table: IndexMap::new(),
            undefined_symbols: HashSet::new(),
            location_counter: 0,
            objects: Vec::new(),
        }
    }

    pub(crate) fn add_input_section(
        &mut self,
        input_section: Rc<Section>,
    ) -> Result<(), LoadableObjectError> {
        self.input_sections.push(input_section);
        Ok(())
    }

    pub(crate) fn add_input_object(
        &mut self,
        input_object: Rc<RelocatableObject>,
    ) -> Result<(), LoadableObjectError> {
        self.objects.push(input_object.clone());
        for section in input_object.inner.borrow_mut().sections.iter() {
            if !SKIP_SECTIONS.contains(section.name().as_str()) {
                self.input_sections.push(section.clone())
            }
        }

        // add symbols to our table
        // we skip first symbol because it's special undefined symbol
        for symbol in &input_object.inner.borrow().symbols[0..] {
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
            self.add_input_object(library.get_object_at(offset)?)?;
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

    fn resolve_expression(&self, expr: Expression) -> u64 {
        let mut total = 0;
        for loc in expr.0 {
            total += match loc {
                Location::SizeOfHeaders => Self::HEADER_SIZE, // TODO: calculate final program headers
                Location::CurrentCounter => self.location_counter,
                Location::Literal(val) => val,
                Location::AlignCounter(alignment) => {
                    utils::align_up(self.location_counter, alignment)
                }
            };
        }

        total
    }

    fn link_time_symbol(&self, name: String, expr: Expression) -> Symbol {
        Symbol::from_cell(SymbolCell {
            name,
            value: self.resolve_expression(expr),
            alignment: 0,
            size: 0,
            section_index: 0,
            symbol_type: SymbolType::NoType,
            section: None,
            flags: SymbolDefFlags::ABSOLUTE,
        })
    }

    fn process_section_definition(
        &mut self,
        definition: SectionDefinition,
    ) -> Result<(), LoadableObjectError> {
        if self.segments.len() == 0 {
            return Err(LoadableObjectError::NoSegments);
        }

        let mut matches = Vec::new();
        for rule in definition.rules {
            let InputRule::MergeSections(pattern) = rule;
            for section in &self.input_sections {
                // TODO: support explicit wildcards
                if section.name().starts_with(&pattern) {
                    matches.push(section.clone());
                }
            }
        }
        let merged =
            OutputSection::from_sections(definition.name.clone(), self.location_counter, matches)?;

        // Add this section to last defined segment
        let last_segment = self.segments.len() - 1;
        self.segments
            .get_index_mut(last_segment)
            .unwrap()
            .1
            .add_section(&merged);

        self.location_counter += merged.size();
        self.output_sections.push(merged);

        Ok(())
    }

    pub(crate) fn build(&mut self, script: Script) -> Result<(), LoadableObjectError> {
        for step in script.steps {
            log::debug!("Executing build step: {:?}", step);
            match step {
                BuildStep::DefineSymbol(name, expr) => {
                    let symbol = self.link_time_symbol(name.clone(), expr);
                    self.symbol_table.insert(name, Rc::new(symbol));
                }
                BuildStep::DefineSegment(name, loc) => {
                    let start = match loc {
                        Location::CurrentCounter => self.location_counter,
                        Location::Literal(literal) => literal,
                        _ => {
                            return Err(LoadableObjectError::SegmentInvalidLocation);
                        }
                    };

                    if !self.segments.contains_key(&name) {
                        let mut file_offset = 0;

                        let prior_segment = (self.segments.len() as i32 - 1)
                            .clamp(0, self.segments.len() as i32)
                            as usize;

                        if let Some(prior_segment) = self.segments.get_index(prior_segment) {
                            file_offset = prior_segment.1.size() + prior_segment.1.file_offset()
                        }

                        self.segments.insert(
                            name.clone(),
                            Segment::builder(name)?
                                .start(start)
                                .file_offset(file_offset)
                                .build(),
                        );
                    }
                }
                BuildStep::DefineSection(definition) => {
                    self.process_section_definition(definition)?;
                }
                BuildStep::UpdateCounter(expr) => {
                    self.location_counter = self.resolve_expression(expr);
                }
            };
        }
        Ok(())
    }

    pub(crate) fn write_object(&mut self, path: PathBuf) -> Result<(), LoadableObjectError> {
        let mut buf = BufWriter::new(File::create(path)?);
        buf.write_all(
            &FileHeaderBuilder::new()
                .entry(0x40000)
                .prog_headers_len(2)
                .build(Endianness::Little),
        )?;

        Ok(())
    }
}

impl std::fmt::Display for LoadableObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[LINKED OBJECT]\n\n")?;

        write!(f, "\n* Input Sections:\n")?;

        write!(f, "{}\n", Section::display_header())?;

        for section in &self.input_sections {
            write!(f, "{}\n", section)?;
        }

        write!(f, "\n* Output Sections:\n")?;
        write!(
            f,
            "{:<20} {:<8} {:<8} {:<8} {:<8}\n",
            "NAME", "OFFSET", "START", "SIZE", "TYPE"
        )?;
        for section in &self.output_sections {
            write!(f, "{}\n", section)?;
        }

        write!(f, "\n* Symbol Table:\n")?;
        write!(f, "{}\n", Symbol::display_header())?;
        for sym in self.symbol_table.values() {
            write!(f, "{}\n", sym)?;
        }

        write!(f, "\n* Program Headers:\n")?;
        write!(
            f,
            "{:<20} {:<8} {:<8} {:<8} {:<8}\n",
            "NAME", "OFFSET", "START", "SIZE", "FLAGS"
        )?;
        for segment in self.segments.values() {
            write!(
                f,
                "{:<20} {:08X} {:08X} {:08X} {}\n",
                segment.name(),
                segment.file_offset(),
                segment.start(),
                segment.size(),
                segment.flags(),
            )?;
        }

        Ok(())
    }
}
