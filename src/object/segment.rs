use std::{fmt, ops::BitOr};

use crate::object::section::OutputSection;

#[allow(dead_code)]
pub(crate) struct Segment {
    name: String,
    start: u64,
    size: u64,
    file_offset: u64,
    pub(crate) sections: Vec<String>,
}

pub(crate) struct SegmentBuilder {
    pub(crate) name: String,
    pub(crate) start: u64,
    pub(crate) size: u64,
    pub(crate) file_offset: u64,
}

#[derive(Debug, Default)]
pub(crate) struct SegmentFlags(u32);

#[derive(Debug, thiserror::Error)]
pub(crate) enum SegmentError {
    #[error("Currently only the following segments are supported: text, data, rodata and bss")]
    UnsupportedSegment,
}

// -------------- SegmentBuilder Impl -------------------
impl SegmentBuilder {
    pub(crate) fn start(mut self, start: u64) -> SegmentBuilder {
        self.start = start;
        self
    }

    pub(crate) fn file_offset(mut self, file_offset: u64) -> SegmentBuilder {
        self.file_offset = file_offset;
        self
    }

    pub(crate) fn build(self) -> Segment {
        Segment {
            name: self.name,
            start: self.start,
            size: self.size,
            file_offset: self.file_offset,
            sections: Vec::new(),
        }
    }
}

// -------------- Segment Impl -------------------
impl Segment {
    pub(crate) fn builder(name: String) -> Result<SegmentBuilder, SegmentError> {
        const ALLOWED_NAMES: [&str; 4] = [
            "text-segment",
            "rodata-segment",
            "data-segment",
            "bss-segment",
        ];

        if !ALLOWED_NAMES.contains(&name.as_str()) {
            return Err(SegmentError::UnsupportedSegment);
        }

        Ok(SegmentBuilder {
            name,
            start: 0,
            size: 0,
            file_offset: 0,
        })
    }

    pub(crate) fn add_section(&mut self, section: &OutputSection) {
        todo!()
        // self.sections.push(section.name);
        // self.size += section.size();
    }

    pub(crate) fn name(&self) -> &str {
        self.name.as_str()
    }

    pub(crate) fn start(&self) -> u64 {
        self.start
    }

    pub(crate) fn size(&self) -> u64 {
        self.size
    }

    pub(crate) fn file_offset(&self) -> u64 {
        self.file_offset
    }

    // Flags is determined by known segment names
    pub(crate) fn flags(&self) -> SegmentFlags {
        match self.name.as_str() {
            "text-segment" => SegmentFlags::READ | SegmentFlags::EXEC,
            "rodata-segment" => SegmentFlags::READ,
            "data-segment" => SegmentFlags::READ | SegmentFlags::WRITE,
            "bss-segment" => SegmentFlags::READ | SegmentFlags::WRITE,
            _ => unreachable!(), // constructor ensures proper naming
        }
    }
}

impl SegmentFlags {
    const EXEC: SegmentFlags = SegmentFlags(1);
    const WRITE: SegmentFlags = SegmentFlags(1 << 1);
    const READ: SegmentFlags = SegmentFlags(1 << 2);
}

impl From<SegmentFlags> for u32 {
    fn from(value: SegmentFlags) -> Self {
        value.0
    }
}

impl fmt::Display for SegmentFlags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut flagstr = String::new();
        if self.0 & Self::READ.0 != 0 {
            flagstr.push_str("R ");
        }
        if self.0 & Self::WRITE.0 != 0 {
            flagstr.push_str("W ");
        }

        if self.0 & Self::EXEC.0 != 0 {
            flagstr.push_str("E ");
        }

        write!(f, "{}", flagstr.trim())
    }
}

impl BitOr for SegmentFlags {
    type Output = SegmentFlags;

    fn bitor(self, rhs: Self) -> Self::Output {
        SegmentFlags(self.0 | rhs.0)
    }
}
