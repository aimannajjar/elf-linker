use indexmap::IndexMap;

use crate::context::{InputSectionId, SymbolId, relocation::RelocationId};

#[derive(Default, Hash, Debug)]
pub(crate) struct InputObjectId(usize);

impl InputObjectId {
    pub(crate) fn new(id: usize) -> Self {
        Self(id)
    }
}
#[derive(Default)]
pub(crate) struct InputObject {
    pub(crate) sections: Vec<InputSectionId>,
    pub(crate) symbols: Vec<SymbolId>,
    pub(crate) relocations: IndexMap<InputSectionId, Vec<RelocationId>>,
}
