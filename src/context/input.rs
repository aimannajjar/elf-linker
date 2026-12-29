use std::{fs::File, io::BufReader};

use crate::context::{InputSectionId, SymbolId};

#[derive(Default, Eq, PartialEq, Hash, Debug, Clone, Copy)]
pub(crate) struct InputObjectId(usize);

impl InputObjectId {
    pub(crate) fn new(id: usize) -> Self {
        Self(id)
    }

    pub(crate) fn index(&self) -> usize {
        self.0
    }
}
pub(crate) struct InputObject {
    pub(crate) reader: BufReader<File>,
    pub(crate) sections: Vec<InputSectionId>,
    pub(crate) symbols: Vec<SymbolId>,
}

impl InputObject {
    pub(crate) fn new(reader: BufReader<File>) -> Self {
        InputObject { reader, sections: Vec::new(), symbols: Vec::new() }
    }
}

