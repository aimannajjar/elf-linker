//! Holds global link state
mod input;
mod relocation;
mod section;
mod symbol;

use std::{fs::File, io::BufReader};

use indexmap::IndexMap;

use crate::parsed::ParsedInputObject;

pub(crate) use self::input::{InputObject, InputObjectId};
pub(crate) use self::relocation::Relocation;
pub(crate) use self::section::{InputSection, InputSectionId};
pub(crate) use self::symbol::{Symbol, SymbolId};

#[derive(Default)]
pub(crate) struct LinkContext {
    input_objects: Vec<InputObject>,
    input_sections: IndexMap<InputSectionId, InputSection>,
    symbols: IndexMap<SymbolId, Symbol>,
    relocations: IndexMap<InputSectionId, Vec<Relocation>>,
}

impl LinkContext {
    pub(crate) fn add_input_object(
        &mut self,
        object: ParsedInputObject,
        reader: BufReader<File>,
    ) -> InputObjectId {
        let object_id = InputObjectId::new(self.input_objects.len());
        let mut context_object = InputObject::new(reader);

        for section in object.sections {
            let section_id = InputSectionId::new(object_id, section.index);
            let section = section.into();
            context_object.sections.push(section_id);
            self.input_sections.insert(section_id, section);
        }

        for symbol in object.symbols {
            let symbol_id = SymbolId::new(
                InputSectionId::new(object_id, symbol.section_index),
                symbol.index,
            );
            let symbol = symbol.into();
            context_object.symbols.push(symbol_id);
            self.symbols.insert(symbol_id, symbol);
        }

        for relocation in object.relocations {
            let section_id = InputSectionId::new(object_id, relocation.section_index);
            let symbol_id = SymbolId::new(section_id, relocation.symbol_index);
            let relocation = relocation.into();
            context_object.symbols.push(symbol_id);
            self.relocations
                .entry(section_id)
                .or_default()
                .push(relocation);
        }

        self.input_objects.push(context_object);
        object_id
    }
}
