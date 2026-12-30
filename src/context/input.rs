use crate::{
    context::{InputSectionId, SymbolId},
    types::ObjectReader,
};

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

#[derive(Debug)]
pub(crate) struct InputObject {
    pub(crate) reader: Box<dyn ObjectReader>,
    pub(crate) sections: Vec<InputSectionId>,
    pub(crate) symbols: Vec<SymbolId>,
}

impl InputObject {
    pub(crate) fn new(reader: Box<dyn ObjectReader>) -> Self {
        InputObject { reader, sections: Vec::new(), symbols: Vec::new() }
    }
}
