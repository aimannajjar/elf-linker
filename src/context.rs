//! Holds global link state
mod input;
mod relocation;
mod section;
mod segment;
mod symbol;

use indexmap::IndexMap;

use crate::LinkerError;
use crate::parsed::ParsedInputObject;
use crate::parsed::symbol::{SymbolDefFlags, SymbolType};

pub(crate) use input::{InputObject, InputObjectId};
pub(crate) use relocation::Relocation;
pub(crate) use section::{InputSection, InputSectionId};
pub(crate) use segment::Segment;
pub(crate) use symbol::{Symbol, SymbolId};

#[derive(Default)]
pub(crate) struct LinkContext {
    input_objects: Vec<InputObject>,
    input_sections: IndexMap<InputSectionId, InputSection>,
    symbols: IndexMap<SymbolId, Symbol>,
    relocations: IndexMap<InputSectionId, Vec<Relocation>>,
    segments: IndexMap<String, Segment>,
    entry: Option<String>,

    // hash tables to facilitate lookups by name
    pub(crate) input_sections_table: IndexMap<String, Vec<InputSectionId>>,
    pub(crate) symbol_table: IndexMap<String, Vec<SymbolId>>,
}

impl LinkContext {
    fn add_input_section(&mut self, section_id: InputSectionId, section: InputSection) {
        self.input_sections_table.entry(section.name.clone()).or_default().push(section_id);
        self.input_sections.insert(section_id, section);
    }

    fn add_symbol(&mut self, id: SymbolId, symbol: Symbol) {
        self.symbol_table.entry(symbol.name.clone()).or_default().push(id);
        self.symbols.insert(id, symbol);
    }

    fn add_relocation(&mut self, section_id: InputSectionId, relocation: Relocation) {
        self.relocations.entry(section_id).or_default().push(relocation);
    }

    pub(crate) fn add_input_object(&mut self, object: ParsedInputObject) -> InputObjectId {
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
            self.add_symbol(symbol_id, symbol);
        }

        for relocation in object.relocations {
            let section_id = InputSectionId(object_id, relocation.section_index);
            let symbol_id = SymbolId::ObjectSymbol(object_id, relocation.symbol_index);
            let relocation = relocation.into();
            context_object.symbols.push(symbol_id);
            self.add_relocation(section_id, relocation);
        }

        self.input_objects.push(context_object);
        object_id
    }

    pub(crate) fn section_mut(&mut self, section_id: InputSectionId) -> &mut InputSection {
        self.input_sections
            .get_mut(&section_id)
            .expect("invalid InputSectionId for this LinkContext")
    }

    pub(crate) fn section(&self, section_id: InputSectionId) -> &InputSection {
        self.input_sections.get(&section_id).expect("invalid InputSectionId for this LinkContext")
    }
}
