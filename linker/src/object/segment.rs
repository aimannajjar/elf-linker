use std::{
    fmt::Display, ops::{BitAnd, BitOr, BitOrAssign}, str::FromStr,
};

#[derive(Debug)]
pub(crate) struct Segment {
    pub(crate) name: String,
    pub(crate) len: usize,
    pub(crate) start: usize,
    pub(crate) flags: SegmentFlags,
}

#[derive(Debug)]
pub(crate) struct SegmentFlags(u32);

impl SegmentFlags {
    const READABLE: Self = Self(1 << 1);
    const PRESENT: Self = Self(1 << 2);
    const WRITABLE: Self = Self(1 << 3);

    pub fn empty() -> Self {
        Self(0)
    }


    pub fn contains(&self, rhs: SegmentFlags) -> bool {
        self.0 & rhs.0 != 0
    }
}

impl BitOr for SegmentFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for SegmentFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitAnd for SegmentFlags {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}


#[derive(Debug, thiserror::Error)]
pub(crate) enum SegmentFlagsError {
    #[error("invalid segment flag {}", 0)]
    ParseError(char),
}

impl Display for SegmentFlags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.contains(Self::WRITABLE) {
            write!(f, "W");
        }

        if self.contains(Self::READABLE) {
            write!(f, "R");
        }

        if self.contains(Self::PRESENT) {
            write!(f, "P");
        }

        write!(f, "\n")
    }
}

impl FromStr for SegmentFlags {
    type Err = SegmentFlagsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut flags = SegmentFlags::empty();
        for c in s.chars() {
            match c {
                'R' => flags |= SegmentFlags::READABLE,
                'W' => flags |= SegmentFlags::WRITABLE,
                'P' => flags |= SegmentFlags::PRESENT,
                _ => {
                    return Err(SegmentFlagsError::ParseError(c));
                }
            }
        }
        Ok(flags)
    }
}
