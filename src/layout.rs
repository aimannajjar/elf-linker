use core::fmt;

use indexmap::IndexMap;

use crate::{
    context::{InputSectionId, LinkContext},
    types::SegmentFlags,
};

#[derive(Debug, thiserror::Error)]
pub(crate) enum LayoutError {
    #[error("Segments can only have literal addresses or location counter")]
    SegmentInvalidLocation,

    #[error("Sections defined before any SEGMENT_START")]
    NoSegments,
}

#[derive(Debug)]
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
    pub(crate) segments: Vec<Segment>,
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
                    .unwrap_or_else(|| panic!("BUG: did not find symbol_id: {:?}", symbol_id));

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

    pub(crate) fn display_header() -> String {
        format!("{:<20} {:<8} {:<8} {:<8} {:<25}", "NAME", "OFFSET", "ADDRESS", "SIZE", "FLAGS",)
    }
}

impl fmt::Display for Segment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:<20} {:08X} {:08X} {:08X} {:25}",
            self.name,
            self.offset,
            self.start,
            self.size,
            format!("{:?}", self.flags),
        )
    }
}
