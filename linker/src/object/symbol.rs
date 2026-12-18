use super::Section;
use std::{
    cell::RefCell,
    ops::{BitOr, BitOrAssign},
    rc::Rc,
    str::FromStr,
};

/// Symbol is thin wrapper around SymbolCell
/// SymbolCell is interior mutable type but Symbol's API abstracts borrow checking
#[derive(Debug)]
pub(crate) struct Symbol {
    inner: RefCell<SymbolCell>,
}

#[derive(Debug)]
pub(crate) struct SymbolCell {
    pub name: String,
    pub value: u64,
    pub alignment: u64,
    pub size: u64,
    pub section_index: usize,
    pub symbol_type: SymbolType,
    pub section: Option<Rc<Section>>,
    pub flags: SymbolDefFlags,
}

#[derive(Debug, Hash, Eq, PartialEq)]
pub(crate) struct SymbolDefFlags(u32);

#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy)]
pub(crate) enum SymbolType {
    NoType,
    Object,
    Function,
    Section,
    File,
    Other(u8),
}

// ------------------- SymbolFlags Impl --------------------

#[derive(Debug, thiserror::Error)]
pub enum SymbolFlagsError {
    #[error("invalid symbol flag: {}", .0)]
    ParseError(char),
}

impl SymbolDefFlags {
    pub(crate) const DEFINED: SymbolDefFlags = Self(1);
    pub(crate) const UNDEFINED: SymbolDefFlags = Self(1 << 1);
    pub(crate) const COMMON: SymbolDefFlags = Self(1 << 2);
    pub(crate) const ABSOLUTE: SymbolDefFlags = Self(1 << 3);
    pub(crate) const OTHER_SPECIAL: SymbolDefFlags = Self(1 << 4);

    pub(crate) fn empty() -> Self {
        SymbolDefFlags(0)
    }

    fn clone(&self) -> Self {
        SymbolDefFlags(self.0)
    }

    pub(crate) fn contains(&self, flags: SymbolDefFlags) -> bool {
        self.0 & flags.0 != 0
    }
}

impl BitOrAssign for SymbolDefFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitOr for SymbolDefFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl FromStr for SymbolDefFlags {
    type Err = SymbolFlagsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut flags = SymbolDefFlags::empty();
        for c in s.chars() {
            match c {
                'D' => flags |= SymbolDefFlags::DEFINED,
                'U' => flags |= SymbolDefFlags::UNDEFINED,
                'C' => flags |= SymbolDefFlags::COMMON,
                _ => {
                    return Err(SymbolFlagsError::ParseError(c));
                }
            }
        }

        Ok(flags)
    }
}

// ------------------- Symbol Impl -----------------

#[derive(Debug, thiserror::Error)]
pub(crate) enum SymbolError {
    #[error("symbol's section_no has not been resolved")]
    UnresolvedSection,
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

    pub(crate) fn size(&self) -> u64 {
        self.inner.borrow().size
    }

    pub(crate) fn value(&self) -> u64 {
        self.inner.borrow().value
    }

    pub(crate) fn alignment(&self) -> u64 {
        self.inner.borrow().alignment
    }

    pub(crate) fn section_index(&self) -> usize {
        self.inner.borrow().section_index
    }

    pub(crate) fn section(&self) -> Option<Rc<Section>> {
        self.inner.borrow().section.clone()
    }

    pub(crate) fn symbol_type(&self) -> SymbolType {
        self.inner.borrow().symbol_type
    }

    pub(crate) fn flags(&self) -> SymbolDefFlags {
        self.inner.borrow().flags.clone()
    }

    pub(crate) fn in_special_section(&self) -> bool {
        self.inner.borrow().flags.0 != 0
    }

    pub(crate) fn is_undefined(&self) -> bool {
        self.flags().contains(SymbolDefFlags::UNDEFINED)
    }

    pub(crate) fn is_common(&self) -> bool {
        self.flags().contains(SymbolDefFlags::COMMON)
    }

    pub(crate) fn is_absolute(&self) -> bool {
        self.flags().contains(SymbolDefFlags::ABSOLUTE)
    }

    pub(crate) fn is_defined(&self) -> bool {
        self.flags().contains(SymbolDefFlags::DEFINED)
    }

    // Typically names are populated by the parser
    // but in ELF, some symbols (like Section symbols) have empty names
    // and must be resolved by looking at different string tables.
    // The parser returns the real name value (which is valid empty), but
    // API consumer may choose to resolve the name to an acutal name
    pub(crate) fn set_name(&self, name: String) {
        self.inner.borrow_mut().name = name;
    }

    pub(crate) fn set_value(&self, value: u64) {
        self.inner.borrow_mut().value = value;
    }

    pub(crate) fn set_section(&self, section: Rc<Section>) {
        self.inner.borrow_mut().section.replace(section);
    }

    pub(crate) fn resolve_value(&self) -> Result<(), SymbolError> {
        let mut inner = self.inner.borrow_mut();
        log::debug!("trying to resolve symbol: '{}'", inner.name);
        let section = inner
            .section
            .as_ref()
            .ok_or(SymbolError::UnresolvedSection)?;

        let section_start = section.start();

        log::debug!(
            "resolved symbol `{}`; it's owner section {:p} starts at {}, old value is {}, new value is {}",
            inner.name,
            *section,
            section_start,
            inner.value,
            inner.value + section_start
        );
        inner.value += section_start;
        Ok(())
    }

    pub(crate) fn display_header() -> String {
        format!(
            "{:<25} {:<8} {:<6} {:<10}{}",
            "NAME", "VALUE", "SIZE", "TYPE", "SECTION"
        )
    }
}

impl std::fmt::Display for Symbol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let section_ref = match self.section() {
            Some(s) => format!("{:p}", &*s),
            None => "0x0".to_string(),
        };

        let section_name = match self.section() {
            Some(s) => &*s.name(),
            None => "-",
        };

        write!(
            f,
            "{:25} {:08X} {:06X} {:10} {:20}",
            self.name(),
            self.value(),
            self.size(),
            format!("{:?}", self.symbol_type()),
            format!("{} ({})", section_name, section_ref),
        )
    }
}
