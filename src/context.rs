//! Holds global link state

use indexmap::IndexMap;

use crate::object::{InputSection, section::InputSectionId};

pub(crate) struct LinkContext {
    input_sections: IndexMap<InputSectionId, InputSection>,
}
