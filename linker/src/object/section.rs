use std::{
    cell::RefCell,
    fmt::Display,
    ops::{BitAnd, BitOr, BitOrAssign},
    str::FromStr,
};

#[derive(Debug)]
pub struct Section {
    inner: RefCell<SectionCell>,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct SectionCell {
    pub name: String,
    pub section_type: SectionType,
    pub size: u64,
    pub start: u64,
    pub file_offset: u64,
    pub flags: SectionFlags,
}

pub struct SectionBuilder {
    name: String,
    section_type: SectionType,
    size: u64,
    start: u64,
    flags: SectionFlags,
    file_offset: u64,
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

impl Display for SectionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SymbolTable => write!(f, "[Symbol Table]"),
            Self::StringTable => write!(f, "[String Table]"),
            Self::SectionStringTable => write!(f, "[Section String Table]"),
            Self::SymbolStringTable => write!(f, "[Symbol String Table]"),
            Self::DynamicSymbolTable => write!(f, "[Dyn Symbol Table]"),
            Self::Program => write!(f, "[Program]"),
            Self::Relocation => write!(f, "[Relocations]"),
            Self::RelocationWithAddend => write!(f, "[RelocationsA]"),
            Self::Uninitialized => write!(f, "[Uninitialized]"),
            Self::Other(o) => write!(f, "[Other ({})]", o),
        }
    }
}

impl SectionBuilder {
    pub(crate) fn build(self) -> Section {
        Section {
            inner: RefCell::new(SectionCell {
                name: self.name,
                section_type: self.section_type,
                size: self.size,
                start: self.start,
                file_offset: self.file_offset,
                flags: self.flags,
            }),
        }
    }

    #[inline]
    pub(crate) fn size(mut self, size: u64) -> Self {
        self.size = size;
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

impl Section {
    pub(crate) fn empty(name: &str, section_type: SectionType) -> SectionBuilder {
        SectionBuilder {
            name: name.into(),
            section_type,
            size: 0,
            start: 0,
            file_offset: 0,
            flags: SectionFlags::empty(),
        }
    }

    pub(crate) fn address(&self) -> u64 {
        let inner = self.inner.borrow();
        inner.start
    }

    pub(crate) fn set_address(&self, start: u64) {
        let mut inner = self.inner.borrow_mut();
        inner.start = start;
    }

    pub(crate) fn set_address_aligned(&self, start: u64, alignment: u64) -> u64 {
        let mut inner = self.inner.borrow_mut();
        let aligned = (start + (alignment - 1)) & !(alignment - 1);
        log::debug!("an aligned address for start {} is {}", aligned, aligned);
        inner.start = aligned;
        aligned
    }

    pub(crate) fn expand(&self, size: u64) {
        self.inner.borrow_mut().size += size as u64;
    }

    pub(crate) fn size(&self) -> u64 {
        self.inner.borrow().size
    }

    pub(crate) fn section_type(&self) -> SectionType {
        self.inner.borrow().section_type
    }

    pub(crate) fn start(&self) -> u64 {
        self.inner.borrow().start
    }

    pub(crate) fn name(&self) -> String {
        self.inner.borrow().name.clone()
    }

    pub(crate) fn file_offset(&self) -> u64 {
        self.inner.borrow().file_offset
    }

    pub(crate) fn display_col_header() -> String {
        format!(
            "{:<20} {:<8} {:<8} {:<12} {}",
            "NAME", "FILE_OFF", "START", "SIZE", "TYPE"
        )
    }
}

impl Display for Section {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:<20} {:08X} {:08X} {:06X}\t{:100}\t(Ref: {:>p})",
            self.name(),
            self.file_offset(),
            self.start(),
            self.size(),
            self.section_type(),
            self
        )
    }
}

#[derive(Debug)]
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
