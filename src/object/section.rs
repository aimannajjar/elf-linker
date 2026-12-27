use std::{
    cell::RefCell,
    fmt::Display,
    ops::{BitAnd, BitOr, BitOrAssign},
    rc::{Rc, Weak},
    str::FromStr,
};

use crate::object::RelocatableObject;

#[derive(Hash, Debug)]
pub(crate) struct InputSectionId {
    input_object: InputObjectId,
    section_index: u16,
}

#[derive(Debug)]
pub(crate) struct InputSection {
    pub(crate) section_no: u16,
    pub(crate) name: String,
    pub(crate) size: u64,
    pub(crate) start: u64,
    pub(crate) flags: SectionFlags,
    pub(crate) file_offset: u64,
    pub(crate) source: Weak<RelocatableObject>,
    pub(crate) section_type: SectionType,
    pub(crate) info: u32,
}

pub struct SectionBuilder {
    section_no: u16,
    name: String,
    section_type: SectionType,
    size: u64,
    start: u64,
    flags: SectionFlags,
    file_offset: u64,
    info: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionType {
    Program,
    Uninitialized,
    SymbolTable,
    DynamicSymbolTable,
    SymbolStringTable,
    SectionStringTable,
    StringTable,
    Relocation,
    RelocationWithAddend,
    Other(u32),
}

/// This represents a collection of sections that have been combined into one large section
/// It has its own distinct Section metadata but also has references to sections it was composed of
#[allow(dead_code)]
#[derive(Debug)]
pub(crate) struct OutputSection {
    section: InputSection,
    pub(crate) segment: String,
    pub(crate) inner_sections: Vec<Rc<InputSection>>,
}

impl SectionBuilder {
    pub(crate) fn build(self) -> InputSection {
        InputSection {
            section_no: self.section_no,
            inner: RefCell::new(SectionCell {
                name: self.name,
                section_type: self.section_type,
                size: self.size,
                start: self.start,
                file_offset: self.file_offset,
                flags: self.flags,
                info: self.info,
                source: Weak::new(),
            }),
        }
    }

    #[inline]
    pub(crate) fn size(mut self, size: u64) -> Self {
        self.size = size;
        self
    }

    #[inline]
    pub(crate) fn section_type(mut self, section_type: SectionType) -> Self {
        self.section_type = section_type;
        self
    }

    #[inline]
    pub(crate) fn info(mut self, info: u32) -> Self {
        self.info = info;
        self
    }

    #[inline]
    pub(crate) fn start(mut self, start: u64) -> Self {
        self.start = start;
        self
    }

    #[inline]
    pub(crate) fn file_offset(mut self, file_offset: u64) -> Self {
        self.file_offset = file_offset;
        self
    }

    #[inline]
    pub(crate) fn flags(mut self, flags: SectionFlags) -> Self {
        self.flags = flags;
        self
    }
}

#[allow(dead_code)]
impl InputSection {
    pub(crate) fn empty(section_no: u16, name: &str, section_type: SectionType) -> SectionBuilder {
        SectionBuilder {
            name: name.into(),
            section_no,
            section_type,
            size: 0,
            start: 0,
            file_offset: 0,
            info: 0,
            flags: SectionFlags::empty(),
        }
    }

    pub(crate) fn address(&self) -> u64 {
        let inner = self.inner.borrow();
        inner.start
    }

    #[inline]
    pub(crate) fn info(&self) -> u32 {
        self.inner.borrow().info
    }

    pub(crate) fn set_address(&self, start: u64) {
        let mut inner = self.inner.borrow_mut();
        inner.start = start;
    }

    pub(crate) fn set_address_aligned(&self, start: u64, alignment: u64) -> u64 {
        let mut inner = self.inner.borrow_mut();
        let aligned = (start + (alignment - 1)) & !(alignment - 1);
        inner.start = aligned;
        aligned
    }

    pub(crate) fn set_source(&self, source: Weak<RelocatableObject>) {
        self.inner.borrow_mut().source = source;
    }

    pub(crate) fn expand(&self, size: u64) {
        self.inner.borrow_mut().size += size as u64;
    }

    pub(crate) fn size(&self) -> u64 {
        self.inner.borrow().size
    }

    pub(crate) fn source(&self) -> Weak<RelocatableObject> {
        self.inner.borrow().source.clone()
    }

    pub(crate) fn flags(&self) -> SectionFlags {
        self.inner.borrow().flags
    }

    pub(crate) fn section_type(&self) -> SectionType {
        self.inner.borrow().section_type
    }

    pub(crate) fn name(&self) -> String {
        self.inner.borrow().name.clone()
    }

    pub(crate) fn file_offset(&self) -> u64 {
        self.inner.borrow().file_offset
    }

    pub(crate) fn display_header() -> String {
        format!(
            "{:<20} {:<8} {:<8} {:<8} {:<25} {}",
            "NAME", "OFFSET", "START", "SIZE", "TYPE", "SOURCE"
        )
    }
}

impl Display for InputSection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut source = String::new();
        if let Some(parent) = self.source().upgrade() {
            source.push_str(&parent.name);
        }

        write!(
            f,
            "{:<20} {:08X} {:08X} {:06X}\t{:25} {}\t(Ref: {:>p})",
            self.name(),
            self.file_offset(),
            self.address(),
            self.size(),
            format!("{:?}", self.section_type()),
            source,
            self
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SectionFlags(u32);

impl SectionFlags {
    pub(crate) const READ: Self = Self(1);
    pub(crate) const ALLOC: Self = Self(1 << 1);
    pub(crate) const WRITE: Self = Self(1 << 2);

    pub fn empty() -> Self {
        Self(0)
    }

    pub fn contains(&self, rhs: SectionFlags) -> bool {
        self.0 & rhs.0 != 0
    }
}

impl BitOr for SectionFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for SectionFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitAnd for SectionFlags {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SectionFlagsError {
    #[error("invalid section flag {}", .0)]
    ParseError(char),
}

impl Display for SectionFlags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.contains(Self::WRITE) {
            write!(f, "W")?;
        }

        if self.contains(Self::READ) {
            write!(f, "R")?;
        }

        if self.contains(Self::ALLOC) {
            write!(f, "P")?;
        }

        write!(f, "\n")
    }
}

impl FromStr for SectionFlags {
    type Err = SectionFlagsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut flags = SectionFlags::empty();
        for c in s.chars() {
            match c {
                'R' => flags |= SectionFlags::READ,
                'W' => flags |= SectionFlags::WRITE,
                'P' => flags |= SectionFlags::ALLOC,
                _ => {
                    return Err(SectionFlagsError::ParseError(c));
                }
            }
        }
        Ok(flags)
    }
}

// ---------------- OutputSection Impl ------------------
#[derive(Debug, thiserror::Error)]
pub enum MergeError {
    #[error("error merging '{}': found two different types: '{:?}' and '{:?}'", .0, .1, .2)]
    SectionTypeMismatch(String, SectionType, SectionType),
}

impl OutputSection {
    /// Creates one combined section composed of inner sections
    /// It sets the size to the total size of all sections
    /// and bitwise ORs their flags
    pub fn from_sections(
        name: String,
        start: u64,
        segment: String,
        sections: Vec<Rc<InputSection>>,
    ) -> Result<OutputSection, MergeError> {
        let mut section_type = None;
        let mut counter = 0;
        let mut flags = SectionFlags::empty();
        for section in &sections {
            section.set_address(start + counter);
            counter += section.size();
            flags |= section.flags();
            if let Some(prev_type) = section_type
                && prev_type != section.section_type()
            {
                return Err(MergeError::SectionTypeMismatch(
                    section.name(),
                    prev_type,
                    section.section_type(),
                ));
            } else {
                section_type = Some(section.section_type());
            }
        }

        Ok(OutputSection {
            section: InputSection::empty(0, &name, SectionType::Program)
                .start(start)
                .size(counter)
                .flags(SectionFlags::empty())
                .section_type(section_type.unwrap_or(SectionType::Uninitialized))
                .build(),
            segment,
            inner_sections: sections,
        })
    }

    pub(crate) fn name(&self) -> String {
        self.section.name()
    }

    pub(crate) fn size(&self) -> u64 {
        self.section.size()
    }
}

impl Display for OutputSection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.section)
    }
}
