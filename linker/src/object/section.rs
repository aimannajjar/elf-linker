use std::{
    fmt::Display,
    ops::{BitAnd, BitOr, BitOrAssign},
    str::FromStr,
};

#[derive(Debug)]
pub struct Section {
    pub name: String,
    pub addr: Option<usize>,
    pub len: usize,
    pub start: usize,
    pub flags: SectionFlags,
}

#[derive(Debug)]
pub struct SectionFlags(u32);

impl SectionFlags {
    const READABLE: Self = Self(1 << 1);
    const PRESENT: Self = Self(1 << 2);
    const WRITABLE: Self = Self(1 << 3);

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
