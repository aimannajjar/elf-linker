//! Script module implement GNU Linker Scripts parsing
//! and also the parsed [Script] abstraction that can be used to
//! guide the linker

use indexmap::IndexMap;

use crate::{
    context::LinkContext,
    elf::{
        header::{self, ElfHeader},
        segment::ElfProgramHeader,
    },
    layout::{Layout, LayoutError, Segment},
    types::SegmentFlags,
    utils,
};

// pub(crate) mod lexer_n;
pub(crate) mod error;
pub(crate) mod parser;
pub(crate) mod token;

/// Script mainly indicate how the output linked object should be composed
#[derive(Debug, Default)]
#[allow(dead_code)]
pub(crate) struct Script {
    pub(crate) output_format: Vec<String>,
    pub(crate) output_arch: Option<String>,
    pub(crate) steps: Vec<BuildStep>,
}

#[derive(Debug)]
pub(crate) struct Expression(pub(crate) Vec<Location>);

#[derive(Debug)]
pub(crate) struct SectionDefinition {
    pub(crate) name: String,
    pub(crate) rules: Vec<InputRule>,
}

#[derive(Debug)]
pub(crate) enum InputRule {
    MergeSections(String), // TODO: allow multiple patterns per merge rule
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Location {
    CurrentCounter,
    Literal(u64),
    AlignCounter(u64),
    SizeOfHeaders,
}

#[derive(Debug)]
pub(crate) enum BuildStep {
    SetEntry(String),
    DefineSegment(String, Location),
    DefineSymbol(String, Expression),
    DefineSection(SectionDefinition),
    UpdateCounter(Expression),
}

impl Script {
    pub(crate) fn empty() -> Self {
        Self::default()
    }

    pub(crate) fn build_layout(self, context: &LinkContext) -> Result<Layout, LayoutError> {
        let segments_count =
            self.steps.iter().filter(|s| matches!(s, BuildStep::DefineSegment(_, _))).count()
                as u64;
        let header_size =
            size_of::<ElfHeader>() as u64 + segments_count * size_of::<ElfProgramHeader>() as u64;

        let mut segments = IndexMap::new();
        let mut link_symbols = IndexMap::new();
        let mut entry = None;
        let mut location_counter = 0u64;
        for step in self.steps {
            log::debug!("Executing build step: {:?}", step);
            match step {
                BuildStep::SetEntry(sym_name) => {
                    entry = Some(sym_name);
                }
                BuildStep::DefineSymbol(name, expr) => {
                    link_symbols.insert(
                        name,
                        Self::resolve_expression(location_counter, expr, header_size),
                    );
                }
                BuildStep::DefineSegment(name, loc) => {
                    let start = match loc {
                        Location::CurrentCounter => location_counter,
                        Location::Literal(literal) => literal,
                        _ => {
                            return Err(LayoutError::SegmentInvalidLocation);
                        }
                    };
                    // TODO: do we need a map
                    segments.insert(
                        name.clone(),
                        Segment {
                            name,
                            start,
                            input_sections: Vec::new(),
                            offset: 0,
                            size: 0,
                            flags: SegmentFlags::default(),
                        },
                    );
                }
                BuildStep::DefineSection(definition) => {
                    let (_, segment) = segments.last_mut().ok_or(LayoutError::NoSegments)?;
                    let mut patterns =
                        definition.rules.into_iter().map(|InputRule::MergeSections(pat)| pat);

                    for (name, ids) in &context.input_sections_table {
                        if patterns.any(|pat| name.starts_with(&pat)) {
                            segment.input_sections.extend(ids.iter().copied());
                        }
                    }

                    let acc = segment
                        .input_sections
                        .iter()
                        .map(|section_id| {
                            let section = context.section(*section_id);
                            (section.size, section.flags)
                        })
                        .reduce(|acc, sec| {
                            let (acc_sz, acc_fl) = acc;
                            let (sz, fl) = sec;
                            (acc_sz | sz, acc_fl | fl)
                        });

                    if let Some((total_sz, or_flags)) = acc {
                        segment.size += total_sz;
                        segment.flags |= or_flags.into();
                    }
                }
                BuildStep::UpdateCounter(expr) => {
                    location_counter =
                        Self::resolve_expression(location_counter, expr, header_size);
                }
            };
        }
        Ok(Layout { entry, link_symbols, segments })
    }

    fn resolve_expression(location_counter: u64, expr: Expression, header_size: u64) -> u64 {
        let mut total = 0;
        for loc in expr.0 {
            total += match loc {
                Location::SizeOfHeaders => header_size, // TODO: calculate final program headers
                Location::CurrentCounter => location_counter,
                Location::Literal(val) => val,
                Location::AlignCounter(alignment) => utils::align_up(location_counter, alignment),
            };
        }
        total
    }
}
