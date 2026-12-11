use std::{ops::BitOrAssign, rc::Rc, str::FromStr};

use super::Section;

#[derive(Debug)]
pub struct SymbolFlags(u32);

#[derive(Debug, thiserror::Error)]
pub enum SymbolFlagsError {
    #[error("invalid symbol flag: {}", 0)]
    ParseError(char),
}

impl SymbolFlags {
    const DEFINED: SymbolFlags = Self(1 << 1);
    const UNDEFINED: SymbolFlags = Self(1 << 2);

    fn empty() -> Self {
        SymbolFlags(0)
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

#[derive(Debug)]
pub struct Symbol {
    pub name: String,
    pub value: usize,
    pub section_no: usize,
    pub section: Option<Rc<Section>>,
    pub flags: SymbolFlags,
}
