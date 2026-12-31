use std::{
    fmt::Display,
    ops::{BitOr, BitOrAssign},
};

/// Symbol is thin wrapper around SymbolCell
/// SymbolCell is interior mutable type but Symbol's API abstracts borrow checking
#[derive(Debug)]
pub(crate) struct ParsedSymbol {
    pub(crate) index: u32,
    pub(crate) name: String,
    pub(crate) value: u64,
    pub(crate) alignment: u64,
    pub(crate) size: u64,
    pub(crate) section_index: u16,
    pub(crate) symbol_type: SymbolType,
    pub(crate) definition: SymbolDefinition,
    pub(crate) binding: SymbolBinding,
}

#[derive(Debug, Default, Hash, Eq, PartialEq, Clone, Copy)]
pub(crate) struct SymbolDefinition(u32);

#[derive(Debug, Default, Hash, Eq, PartialEq, Clone, Copy)]
pub(crate) struct SymbolBinding(pub(crate) u32);

#[derive(Debug, Default, Hash, Eq, PartialEq, Clone, Copy)]
pub(crate) enum SymbolType {
    #[default]
    NoType,
    Object,
    Function,
    Section,
    File,
    Other(u8),
}

impl ParsedSymbol {
    pub(crate) fn in_special_section(&self) -> bool {
        self.definition != SymbolDefinition::DEFINED
    }
}

// ------------------- SymbolDefintion Impl --------------------
impl SymbolDefinition {
    pub(crate) const DEFINED: SymbolDefinition = Self(1);
    pub(crate) const UNDEFINED: SymbolDefinition = Self(1 << 1);
    pub(crate) const COMMON: SymbolDefinition = Self(1 << 2);
    pub(crate) const ABSOLUTE: SymbolDefinition = Self(1 << 3);
    pub(crate) const OTHER_SPECIAL: SymbolDefinition = Self(1 << 4);

    pub(crate) fn is_defined(&self) -> bool {
        self.contains(Self::DEFINED)
    }

    pub(crate) fn is_undefined(&self) -> bool {
        self.contains(Self::UNDEFINED)
    }

    pub(crate) fn is_common(&self) -> bool {
        self.contains(Self::COMMON)
    }

    pub(crate) fn contains(&self, flags: SymbolDefinition) -> bool {
        self.0 & flags.0 != 0
    }
}

impl BitOrAssign for SymbolDefinition {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitOr for SymbolDefinition {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl Display for SymbolDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = match *self {
            Self::DEFINED => "DEF",
            Self::UNDEFINED => "UND",
            Self::COMMON => "COM",
            Self::ABSOLUTE => "ABS",
            Self::OTHER_SPECIAL => &format!("Other ({})", self.0),
            _ => panic!("BUG: malformed symbol definition"),
        };
        write!(f, "{}", out)
    }
}

// ------------- SymbolBinding Impl -------------
impl SymbolBinding {
    pub(crate) const LOCAL: SymbolBinding = Self(1);
    pub(crate) const GLOBAL: SymbolBinding = Self(1 << 1);
    pub(crate) const WEAK: SymbolBinding = Self(1 << 2);
    pub(crate) const OTHER: SymbolBinding = Self(1 << 3);

    pub(crate) fn is_local(&self) -> bool {
        self.contains(Self::LOCAL)
    }

    pub(crate) fn is_global(&self) -> bool {
        self.contains(Self::GLOBAL)
    }

    pub(crate) fn is_weak(&self) -> bool {
        self.contains(Self::WEAK)
    }

    pub(crate) fn contains(&self, flags: SymbolBinding) -> bool {
        self.0 & flags.0 != 0
    }
}

impl BitOrAssign for SymbolBinding {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitOr for SymbolBinding {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl Display for SymbolBinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = match *self {
            Self::LOCAL => "LOCAL",
            Self::GLOBAL => "GLOBAL",
            Self::WEAK => "WEAK",
            Self::OTHER => &format!("Other ({})", self.0),
            _ => panic!("BUG: malformed symbol binding"),
        };
        write!(f, "{}", out)
    }
}

