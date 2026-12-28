use std::collections::HashMap;

use indexmap::IndexMap;

use crate::{
    elf::{self, segment::ElfProgramHeader},
    script::{BuildStep, Expression, InputRule, Location, Script},
    utils,
};

pub(crate) struct SegmentLayout {
    pub(crate) start: u64,
    pub(crate) input_patterns: Vec<String>,
}

pub(crate) struct Layout {
    pub(crate) entry: Option<String>,
    pub(crate) link_symbols: HashMap<String, u64>,
    pub(crate) segments: IndexMap<String, SegmentLayout>,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum LayoutError {
    #[error("Segments can only have literal addresses or location counter")]
    SegmentInvalidLocation,

    #[error("Currently only the following segments are supported: text, data, rodata and bss")]
    UnsupportedSegment,

    #[error("Sections defined before any SEGMENT_START")]
    NoSegments,
}

impl Layout {
    const HEADER_SIZE: u64 =
        size_of::<elf::header::ElfHeader>() as u64 + 6 * size_of::<ElfProgramHeader>() as u64;

    pub(crate) fn from_script(script: Script) -> Result<Layout, LayoutError> {
        let mut segments = IndexMap::new();
        let mut link_symbols = HashMap::new();
        let mut entry = None;
        let mut location_counter = 0u64;
        for step in script.steps {
            log::debug!("Executing build step: {:?}", step);
            match step {
                BuildStep::SetEntry(sym_name) => {
                    entry = Some(sym_name);
                }
                BuildStep::DefineSymbol(name, expr) => {
                    link_symbols.insert(name, Self::resolve_expression(location_counter, expr));
                }
                BuildStep::DefineSegment(name, loc) => {
                    let start = match loc {
                        Location::CurrentCounter => location_counter,
                        Location::Literal(literal) => literal,
                        _ => {
                            return Err(LayoutError::SegmentInvalidLocation);
                        }
                    };
                    segments.insert(name, SegmentLayout { start, input_patterns: Vec::new() });
                }
                BuildStep::DefineSection(definition) => {
                    let (_, segment) = segments.last_mut().ok_or(LayoutError::NoSegments)?;
                    segment.input_patterns.extend(
                        definition.rules.into_iter().map(|InputRule::MergeSections(pat)| pat),
                    );
                }
                BuildStep::UpdateCounter(expr) => {
                    location_counter = Layout::resolve_expression(location_counter, expr);
                }
            };
        }
        Ok(Layout { entry, link_symbols, segments })
    }

    fn resolve_expression(location_counter: u64, expr: Expression) -> u64 {
        let mut total = 0;
        for loc in expr.0 {
            total += match loc {
                Location::SizeOfHeaders => Self::HEADER_SIZE, // TODO: calculate final program headers
                Location::CurrentCounter => location_counter,
                Location::Literal(val) => val,
                Location::AlignCounter(alignment) => utils::align_up(location_counter, alignment),
            };
        }

        total
    }
}
