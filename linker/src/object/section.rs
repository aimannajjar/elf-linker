use std::{
    cell::RefCell,
    collections::HashMap,
    fmt::{Alignment, Display},
    ops::{BitAnd, BitOr, BitOrAssign},
    rc::Rc,
    str::FromStr,
};

use crate::object::ObjectFile;

#[derive(Debug)]
pub struct Section {
    inner: RefCell<SectionCell>,
}

#[derive(Debug)]
pub struct SectionCell {
    pub name: String,
    pub size: usize,
    pub start: usize,
    pub flags: SectionFlags,
    pub source_sections: Vec<(Rc<ObjectFile>, Rc<Section>)>,
}

pub struct SectionBuilder {
    pub name: String,
    pub size: usize,
    pub start: usize,
    pub flags: SectionFlags,
}

impl SectionBuilder {
    pub(crate) fn build(self) -> Section {
        Section {
            inner: RefCell::new(SectionCell {
                name: self.name,
                size: self.size,
                start: self.start,
                flags: self.flags,
                source_sections: Vec::new(),
            }),
        }
    }

    #[inline]
    pub(crate) fn size(mut self, size: usize) -> Self {
        self.size = size;
        self
    }

    #[inline]
    pub(crate) fn start(mut self, start: usize) -> Self {
        self.start = start;
        self
    }

    #[inline]
    pub(crate) fn flags(mut self, flags: SectionFlags) -> Self {
        self.flags = flags;
        self
    }
}

impl Section {
    pub(crate) fn empty(name: &str) -> SectionBuilder {
        SectionBuilder {
            name: name.into(),
            size: 0,
            start: 0,
            flags: SectionFlags::empty(),
        }
    }

    pub(crate) fn add_input_section(
        &mut self,
        object_file: Rc<ObjectFile>,
        input_section: Rc<Section>,
    ) {
        let mut inner = self.inner.borrow_mut();
        inner.size += input_section.size();
        inner
            .source_sections
            .push((object_file.clone(), input_section.clone()));
    }

    pub(crate) fn set_address_aligned(&self, start: usize, alignment: usize) -> usize {
        let mut inner = self.inner.borrow_mut();
        let start = (start + (alignment - 1)) & !(alignment - 1);
        inner.start = start;
        start
    }

    pub(crate) fn size(&self) -> usize {
        self.inner.borrow().size
    }

    pub(crate) fn start(&self) -> usize {
        self.inner.borrow().start
    }

    pub(crate) fn name(&self) -> String {
        self.inner.borrow().name.clone()
    }
}

impl Display for Section {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\t{}\t{}", self.name(), self.start(), self.size())
    }
}

#[derive(Debug)]
pub struct SectionFlags(u32);

impl SectionFlags {
    const READABLE: Self = Self(1);
    const PRESENT: Self = Self(1 << 1);
    const WRITABLE: Self = Self(1 << 2);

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
pub enum SegmentFlagsError {
    #[error("invalid section flag {}", 0)]
    ParseError(char),
}

impl Display for SectionFlags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.contains(Self::WRITABLE) {
            write!(f, "W")?;
        }

        if self.contains(Self::READABLE) {
            write!(f, "R")?;
        }

        if self.contains(Self::PRESENT) {
            write!(f, "P")?;
        }

        write!(f, "\n")
    }
}

impl FromStr for SectionFlags {
    type Err = SegmentFlagsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut flags = SectionFlags::empty();
        for c in s.chars() {
            match c {
                'R' => flags |= SectionFlags::READABLE,
                'W' => flags |= SectionFlags::WRITABLE,
                'P' => flags |= SectionFlags::PRESENT,
                _ => {
                    return Err(SegmentFlagsError::ParseError(c));
                }
            }
        }
        Ok(flags)
    }
}
