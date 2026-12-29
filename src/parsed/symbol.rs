use std::{
    cell::RefCell,
    fmt::Display,
    ops::{BitOr, BitOrAssign},
    rc::Rc,
};

use crate::parsed::section::ParsedInputSection;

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
    pub(crate) flags: SymbolDefFlags,
}

#[derive(Debug, Default, Hash, Eq, PartialEq, Clone, Copy)]
pub(crate) struct SymbolDefFlags(u32);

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
        self.flags != SymbolDefFlags::DEFINED
    }
}

// ------------------- SymbolFlags Impl --------------------

impl SymbolDefFlags {
    pub(crate) const DEFINED: SymbolDefFlags = Self(1);
    pub(crate) const UNDEFINED: SymbolDefFlags = Self(1 << 1);
    pub(crate) const COMMON: SymbolDefFlags = Self(1 << 2);
    pub(crate) const ABSOLUTE: SymbolDefFlags = Self(1 << 3);
    pub(crate) const OTHER_SPECIAL: SymbolDefFlags = Self(1 << 4);

    fn clone(&self) -> Self {
        SymbolDefFlags(self.0)
    }

    pub(crate) fn is_defined(&self) -> bool {
        self.contains(Self::DEFINED)
    }

    pub(crate) fn is_undefined(&self) -> bool {
        self.contains(Self::UNDEFINED)
    }

    pub(crate) fn is_common(&self) -> bool {
        self.contains(Self::COMMON)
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

impl Display for SymbolDefFlags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = match *self {
            Self::DEFINED => "DEF",
            Self::UNDEFINED => "UND",
            Self::COMMON => "COM",
            Self::ABSOLUTE => "ABS",
            Self::OTHER_SPECIAL => &format!("Other ({})", self.0),
            _ => panic!("BUG: malformed symbol flags"),
        };
        write!(f, "{}", out)
    }
}

// ------------------- Symbol Impl -----------------

#[derive(Debug, thiserror::Error)]
pub(crate) enum SymbolError {
    #[error("symbol's section_no has not been resolved")]
    UnresolvedSection,
}

impl ParsedSymbol {
    // pub(crate) fn resolve_value(&self) -> Result<(), SymbolError> {
    //     let mut inner = self.inner.borrow_mut();
    //     log::debug!("trying to resolve symbol: '{}'", inner.name);
    //     let section = inner
    //         .section
    //         .as_ref()
    //         .ok_or(SymbolError::UnresolvedSection)?;
    //
    //     let section_start = section.address();
    //
    //     log::debug!(
    //         "resolved symbol `{}`'s value to {:08X}",
    //         inner.name,
    //         inner.value + section_start
    //     );
    //     inner.value += section_start;
    //     Ok(())
    // }
    //
    // pub(crate) fn display_header() -> String {
    //     format!(
    //         "{:<25} {:<8} {:<6} {:10} {:<5}{}",
    //         "NAME", "VALUE", "SIZE", "TYPE", "DEF", "SECTION"
    //     )
    // }
}

// impl std::fmt::Display for Symbol {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         let section_ref = match self.section() {
//             Some(s) => format!("{:p}", &*s),
//             None => "0x0".to_string(),
//         };
//
//         let section_name = match self.section() {
//             Some(s) => &*s.name(),
//             None => "-",
//         };
//
//         write!(
//             f,
//             "{:25} {:08X} {:06X} {:10} {:5} {:20}",
//             self.name(),
//             self.value(),
//             self.size(),
//             format!("{:?}", self.symbol_type()),
//             format!("{}", self.flags()),
//             format!("{} ({})", section_name, section_ref),
//         )
//     }
// }
