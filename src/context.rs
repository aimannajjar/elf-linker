//! Holds global link state
mod input;
mod relocation;
mod section;
mod symbol;

use std::{fs::File, io::BufReader};

use indexmap::IndexMap;

use crate::object::{ParsedInputObject, ParsedInputSection};

pub(crate) use self::input::{InputObject, InputObjectId};
pub(crate) use self::section::{InputSectionId, InputSection};
pub(crate) use self::symbol::{SymbolId, Symbol};

#[derive(Default)]
pub(crate) struct LinkContext {
    input_objects: Vec<ParsedInputObject>,
    input_sections: IndexMap<InputSectionId, ParsedInputSection>,
}

impl LinkContext {
    pub(crate) fn add_input_object(
        &mut self,
        object: ParsedInputObject,
        reader: BufReader<File>,
    ) -> InputObjectId {
        
        // Let's create sections




        self.input_objects.push(object);

        InputObjectId::new(self.input_objects.len() - 1)
    }
}
