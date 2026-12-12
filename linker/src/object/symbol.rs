use std::{cell::RefCell, ops::BitOrAssign, rc::Rc, str::FromStr};

use crate::object::RelocatableObjectFile;

use super::Section;

#[derive(Debug)]
pub(crate) struct SymbolFlags(u32);

#[derive(Debug, thiserror::Error)]
pub enum SymbolFlagsError {
    #[error("invalid symbol flag: {}", .0)]
    ParseError(char),
}

impl SymbolFlags {
    pub(crate) const DEFINED: SymbolFlags = Self(1);
    pub(crate) const UNDEFINED: SymbolFlags = Self(1 << 1);

    fn empty() -> Self {
        SymbolFlags(0)
    }

    fn clone(&self) -> Self {
        SymbolFlags(self.0)
    }

    pub(crate) fn contains(&self, flags: SymbolFlags) -> bool {
        self.0 & flags.0 != 0
    }
}

impl BitOrAssign for SymbolFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl FromStr for SymbolFlags {
    type Err = SymbolFlagsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut flags = SymbolFlags::empty();
        for c in s.chars() {
            match c {
                'D' => flags |= SymbolFlags::DEFINED,
                'U' => flags |= SymbolFlags::UNDEFINED,
                _ => {
                    return Err(SymbolFlagsError::ParseError(c));
                }
            }
        }

        Ok(flags)
    }
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum SymbolError {
    #[error("symbol's section_no has not been resolved")]
    UnresolvedSection,
}

#[derive(Debug)]
pub(crate) struct Symbol {
    inner: RefCell<SymbolCell>,
}

impl Symbol {
    // TODO offer different builder mechaism that hides SymbolCell
    pub(crate) fn from_cell(cell: SymbolCell) -> Self {
        Symbol {
            inner: RefCell::new(cell),
        }
    }

    pub(crate) fn name(&self) -> String {
        self.inner.borrow().name.clone()
    }

    pub(crate) fn size(&self) -> usize {
        self.inner.borrow().size
    }

    pub(crate) fn value(&self) -> usize {
        self.inner.borrow().value
    }

    pub(crate) fn section_no(&self) -> usize {
        self.inner.borrow().section_no
    }

    pub(crate) fn flags(&self) -> SymbolFlags {
        self.inner.borrow().flags.clone()
    }

    pub(crate) fn is_undefined(&self) -> bool {
        self.flags().contains(SymbolFlags::UNDEFINED)
    }

    pub(crate) fn set_section(&self, section: Rc<Section>) {
        self.inner.borrow_mut().section.replace(section);
    }

    pub(crate) fn resolve_value(&self) -> Result<(), SymbolError> {
        let mut inner = self.inner.borrow_mut();
        println!("My section is {}", inner.section.as_ref().unwrap());
        inner.value += inner
            .section
            .as_ref()
            .ok_or(SymbolError::UnresolvedSection)?
            .start();
        println!("My new value is {}", inner.value);
        Ok(())
    }
}

impl std::fmt::Display for Symbol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\t{}", self.name(), self.value())
    }
}

#[derive(Debug)]
pub(crate) struct SymbolCell {
    pub name: String,
    pub value: usize,
    pub size: usize,
    pub section_no: usize,
    pub section: Option<Rc<Section>>,
    pub flags: SymbolFlags,
}
