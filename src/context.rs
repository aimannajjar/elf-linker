//! Holds global link state
mod input;
mod relocation;
mod section;
mod symbol;

use std::collections::HashMap;
use std::fmt;
use std::sync::LazyLock;

use indexmap::IndexMap;

use crate::layout::Layout;
use crate::parsed::symbol::{SymbolDefFlags, SymbolType};
use crate::{layout::Segment, parsed::ParsedInputObject};

pub(crate) use input::{InputObject, InputObjectId};
pub(crate) use relocation::Relocation;
pub(crate) use section::{InputSection, InputSectionId};
pub(crate) use symbol::{Symbol, SymbolId};

#[derive(Debug, thiserror::Error)]
pub enum ContextError {
    #[error("multiple definitions found for symbol: '{}'" , .0)]
    MultipleSymbolDefinitions(String),
}

enum ResolverResult {
    First,
    Second,
}

#[derive(Default)]
pub(crate) struct LinkContext {
    pub(crate) input_objects: Vec<InputObject>,
    pub(crate) input_sections: IndexMap<InputSectionId, InputSection>,
    pub(crate) symbols: IndexMap<SymbolId, Symbol>,
    pub(crate) relocations: IndexMap<InputSectionId, Vec<Relocation>>,
    pub(crate) segments: Vec<Segment>,
    pub(crate) entry: Option<String>,

    // hash tables to facilitate lookups by name
    pub(crate) input_sections_table: IndexMap<String, Vec<InputSectionId>>,
    pub(crate) symbol_table: IndexMap<String, SymbolId>,
}

impl LinkContext {
    fn add_input_section(&mut self, section_id: InputSectionId, section: InputSection) {
        log::debug!("adding input section: {}", &section.name);
        self.input_sections_table.entry(section.name.clone()).or_default().push(section_id);
        self.input_sections.insert(section_id, section);
    }

    fn add_symbol(&mut self, id: SymbolId, symbol: Symbol) -> Result<(), ContextError> {
        log::debug!("adding symbol '{}'", symbol.name);
        if self.symbol_table.contains_key(&symbol.name) {
            let first = self.symbol(&self.symbol_table[&symbol.name]);
            if let ResolverResult::Second = Self::resolve_duplicates(first, &symbol)? {
                self.symbol_table.insert(symbol.name.clone(), id);
                self.symbols.insert(id, symbol);
            }
        } else {
            self.symbol_table.insert(symbol.name.clone(), id);
            self.symbols.insert(id, symbol);
        }
        Ok(())
    }

    fn add_relocation(&mut self, section_id: InputSectionId, relocation: Relocation) {
        self.relocations.entry(section_id).or_default().push(relocation);
    }

    pub(crate) fn add_input_object(
        &mut self,
        object: ParsedInputObject,
    ) -> Result<InputObjectId, ContextError> {
        let object_id = InputObjectId::new(self.input_objects.len());
        let mut context_object = InputObject::new(object.source);

        for section in object.sections {
            let section_id = InputSectionId(object_id, section.index);
            let section = section.into();
            context_object.sections.push(section_id);
            self.add_input_section(section_id, section);
        }

        for symbol in object.symbols {
            let symbol_id = SymbolId::ObjectSymbol(object_id, symbol.index);
            let section =
                symbol.flags.is_defined().then(|| InputSectionId(object_id, symbol.section_index));
            let mut symbol: Symbol = symbol.into();
            symbol.section = section;
            context_object.symbols.push(symbol_id);

            if let Some(section_id) = section {
                self.section_mut(section_id).add_symbol(symbol_id);
            }
            self.add_symbol(symbol_id, symbol)?;
        }

        for relocation in object.relocations {
            let section_id = InputSectionId(object_id, relocation.section_index);
            let symbol_id = SymbolId::ObjectSymbol(object_id, relocation.symbol_index);
            let relocation = Relocation::from_parsed(relocation, symbol_id);
            self.add_relocation(section_id, relocation);
        }

        self.input_objects.push(context_object);
        Ok(object_id)
    }

    pub(crate) fn add_layout(&mut self, layout: Layout) -> Result<(), ContextError> {
        self.segments = layout.segments;
        self.entry = layout.entry;
        layout
            .link_symbols
            .into_iter()
            .map(|(name, value)| {
                (
                    SymbolId::LinkerSymbol(value),
                    Symbol {
                        name,
                        value,
                        _alignment: 0,
                        symbol_type: SymbolType::NoType,
                        flags: SymbolDefFlags::ABSOLUTE,
                        size: 0,
                        section: None,
                    },
                )
            })
            .map(|(id, symbol)| self.add_symbol(id, symbol))
            .collect::<Result<_, _>>()
    }

    pub(crate) fn section_mut(&mut self, section_id: InputSectionId) -> &mut InputSection {
        self.input_sections
            .get_mut(&section_id)
            .expect("invalid InputSectionId for this LinkContext")
    }

    pub(crate) fn section(&self, section_id: &InputSectionId) -> &InputSection {
        self.input_sections.get(section_id).expect("invalid InputSectionId for current context")
    }

    pub(crate) fn symbol(&self, symbol_id: &SymbolId) -> &Symbol {
        self.symbols.get(symbol_id).expect("invalid SymbolId for current context")
    }

    fn resolve_duplicates<'a>(
        first: &'a Symbol,
        second: &'a Symbol,
    ) -> Result<ResolverResult, ContextError> {
        type ResolutionFn =
            for<'a> fn(&'a Symbol, &'a Symbol) -> Result<ResolverResult, ContextError>;

        static VTABLE: LazyLock<HashMap<SymbolDefFlags, ResolutionFn>> = LazyLock::new(|| {
            let mut map = HashMap::new();

            assert!(
                map.insert(
                    SymbolDefFlags::COMMON | SymbolDefFlags::COMMON,
                    LinkContext::resolve_two_commons as ResolutionFn,
                )
                .is_none()
            );

            assert!(
                map.insert(
                    SymbolDefFlags::COMMON | SymbolDefFlags::UNDEFINED,
                    LinkContext::resolve_using_common as ResolutionFn,
                )
                .is_none()
            );

            assert!(
                map.insert(
                    SymbolDefFlags::DEFINED | SymbolDefFlags::UNDEFINED,
                    LinkContext::resolve_using_defined as ResolutionFn,
                )
                .is_none()
            );

            assert!(
                map.insert(
                    SymbolDefFlags::UNDEFINED | SymbolDefFlags::UNDEFINED,
                    LinkContext::resolve_two_undefined as ResolutionFn,
                )
                .is_none()
            );

            assert!(
                map.insert(
                    SymbolDefFlags::DEFINED | SymbolDefFlags::DEFINED,
                    LinkContext::resolve_two_defined as ResolutionFn,
                )
                .is_none()
            );

            assert!(
                map.insert(
                    SymbolDefFlags::DEFINED | SymbolDefFlags::COMMON,
                    LinkContext::resolve_using_defined as ResolutionFn,
                )
                .is_none()
            );

            map
        });

        let combined = (&first).flags | (&second).flags;
        let resolver = VTABLE.get(&combined).expect("BUG: resolver undefined");

        resolver(first, second)
    }

    fn resolve_two_commons<'a>(
        first: &'a Symbol,
        second: &'a Symbol,
    ) -> Result<ResolverResult, ContextError> {
        assert!(first.is_common() && second.is_common());
        if second.size > first.size {
            Ok(ResolverResult::Second)
        } else {
            Ok(ResolverResult::First)
        }
    }

    fn resolve_two_undefined<'a>(
        first: &'a Symbol,
        _second: &'a Symbol,
    ) -> Result<ResolverResult, ContextError> {
        assert!(first.is_undefined() && _second.is_undefined());
        Ok(ResolverResult::First)
    }

    fn resolve_two_defined<'a>(
        first: &'a Symbol,
        second: &'a Symbol,
    ) -> Result<ResolverResult, ContextError> {
        assert!(first.is_defined() && second.is_defined());
        Err(ContextError::MultipleSymbolDefinitions(first.name.clone()))
    }

    fn resolve_using_defined<'a>(
        first: &'a Symbol,
        second: &'a Symbol,
    ) -> Result<ResolverResult, ContextError> {
        assert!(first.is_defined() != second.is_defined());
        if second.is_defined() { Ok(ResolverResult::Second) } else { Ok(ResolverResult::First) }
    }

    fn resolve_using_common<'a>(
        first: &'a Symbol,
        second: &'a Symbol,
    ) -> Result<ResolverResult, ContextError> {
        assert!(first.is_common() != second.is_common());
        if second.is_common() { Ok(ResolverResult::Second) } else { Ok(ResolverResult::First) }
    }
}

impl fmt::Display for LinkContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "[LinkContext]")?;
        for (i, object) in self.input_objects.iter().enumerate() {
            writeln!(f, "------------ Input Object: {} --------------", i)?;

            writeln!(f, "SECTIONS")?;
            writeln!(f, "{}", InputSection::display_header())?;
            for section_id in &object.sections {
                let section = self.section(section_id);
                writeln!(f, "{}", section)?;
            }

            writeln!(f, "\nSYMBOLS")?;
            writeln!(f, "{}", Symbol::display_header())?;
            for symbol_id in &object.symbols {
                let symbol = self.symbol(symbol_id);
                writeln!(f, "{}", symbol)?;
            }

            writeln!(f, "\nRELOCATIONS")?;
            writeln!(f, "{:<20} {:<8} {:<15} {:<20}", "SECTION", "OFFSET", "TYPE", "SYMBOL")?;
            for (section_id, relocations) in &self.relocations {
                let section = self.section(section_id);
                for relocation in relocations {
                    let symbol = self.symbol(&relocation.symbol);
                    writeln!(
                        f,
                        "{:<20} {:08X} {:<15} {:<20}",
                        section.name,
                        relocation.offset,
                        format!("{:?}", relocation.relocation_type),
                        symbol.name,
                    )?;
                }
            }
        }

        writeln!(f, "\n------------ Linked Image --------------")?;

        writeln!(f, "SEGMENTS")?;
        writeln!(f, "{}", Segment::display_header())?;
        for segment in &self.segments {
            writeln!(f, "{}", segment)?;
        }

        writeln!(f, "\nSYMBOLS")?;
        writeln!(f, "{}", Symbol::display_header())?;
        for (_, symbol_id) in &self.symbol_table {
            let symbol = self.symbol(symbol_id);
            writeln!(f, "{}", symbol)?;
        }

        Ok(())
    }
}
