pub(crate) mod error;
mod input;
mod loadable;
pub(crate) mod parser;
mod relocation;
pub(crate) mod section;
mod segment;
mod serializer;
mod symbol;

pub(crate) use self::input::ParsedInputObject;
// pub(crate) use self::loadable::LoadableObject;
pub(crate) use self::relocation::{ParsedRelocation, RelocationType};
pub(crate) use self::section::ParsedInputSection;
