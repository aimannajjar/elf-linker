use indexmap::IndexMap;

use crate::{
    context::{InputSectionId, LinkContext},
    types::SegmentFlags,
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
    pub(crate) name: String,
    pub(crate) start: u64,
    pub(crate) size: u64,
    pub(crate) offset: u64, /* file offset */
    pub(crate) flags: SegmentFlags,
    pub(crate) input_sections: Vec<InputSectionId>,
}

pub(crate) struct Layout {
    pub(crate) entry: Option<String>,
    pub(crate) link_symbols: IndexMap<String, u64>,
    pub(crate) segments: IndexMap<String, Segment>,
}

impl Segment {
    pub(crate) fn resolve_sections(&mut self, context: &mut LinkContext) {
        let mut counter = self.start;
        for section_id in &self.input_sections {
            let section = context
                .input_sections
                .get_mut(section_id)
                .expect("BUG: unexpected collection mutation");
            section.start = counter;
            counter += section.size;
            log::debug!("resolved section {:?} start to {}", section_id, section.start);

            // resolve symbols for this section
            for symbol_id in &section.symbols {
                let symbol = context
                    .symbols
                    .get_mut(symbol_id)
                    .expect("BUG: unexpected collection mutation");

                log::debug!(
                    "resolved symbol {:?} value from {} to {}",
                    symbol_id,
                    symbol.value,
                    symbol.value + self.start
                );
                symbol.value += self.start;
            }
        }
    }
}
