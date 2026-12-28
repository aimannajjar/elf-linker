use indexmap::IndexMap;

use crate::context::{InputSectionId, LinkContext};
use crate::{
    elf::{header::ElfHeader, segment::ElfProgramHeader},
    script::{BuildStep, Expression, InputRule, Location, Script},
    utils,
};

#[derive(Debug, thiserror::Error)]
pub(crate) enum LayoutError {
    #[error("Segments can only have literal addresses or location counter")]
    SegmentInvalidLocation,

    #[error("Currently only the following segments are supported: text, data, rodata and bss")]
    UnsupportedSegment,

    #[error("Sections defined before any SEGMENT_START")]
    NoSegments,
}

pub(crate) struct SegmentSpec {
    pub(crate) start: u64,
    pub(crate) input_patterns: Vec<String>,
}

pub(crate) struct Segment {
    pub(crate) start: u64,
    pub(crate) size: u64,
    pub(crate) offset: u64, /* file offset */
    pub(crate) input_sections: Vec<InputSectionId>,
}

pub(crate) struct Layout {
    pub(crate) entry: Option<String>,
    pub(crate) link_symbols: IndexMap<String, u64>,
    pub(crate) segments: IndexMap<String, Segment>,
}

impl Layout {
    pub(crate) const HEADER_SIZE: u64 =
        size_of::<ElfHeader>() as u64 + 6 * size_of::<ElfProgramHeader>() as u64;

}
