use std::{fs::File, io::BufReader};

use indexmap::IndexMap;

use crate::context::{InputSectionId, Relocation, SymbolId};

#[derive(Default, Eq, PartialEq, Hash, Debug, Clone, Copy)]
pub(crate) struct InputObjectId(usize);

impl InputObjectId {
    pub(crate) fn new(id: usize) -> Self {
        Self(id)
    }
}
pub(crate) struct InputObject {
    reader: BufReader<File>,
    pub(crate) sections: Vec<InputSectionId>,
    pub(crate) symbols: Vec<SymbolId>,
    pub(crate) relocations: IndexMap<InputSectionId, Vec<Relocation>>,
}

impl InputObject {
    pub(crate) fn new(reader: BufReader<File>) -> Self {
        InputObject {
            reader,
            sections: Vec::new(),
            symbols: Vec::new(),
            relocations: IndexMap::new(),
        }
    }
}
