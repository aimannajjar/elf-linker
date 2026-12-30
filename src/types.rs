use std::{
    fmt::{self, Debug},
    io::{BufRead, Seek},
    ops::{BitOr, BitOrAssign},
};

use crate::parsed::section::SectionFlags;

#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub(crate) struct SegmentFlags(u32);

pub(crate) trait ObjectReader: BufRead + Seek + Debug {}
impl<T: BufRead + Seek + Debug + ?Sized> ObjectReader for T {}

impl SegmentFlags {
    const EXEC: SegmentFlags = SegmentFlags(1);
    const WRITE: SegmentFlags = SegmentFlags(1 << 1);
    const READ: SegmentFlags = SegmentFlags(1 << 2);
}

impl BitOr<SegmentFlags> for SegmentFlags {
    type Output = SegmentFlags;

    fn bitor(self, rhs: SegmentFlags) -> Self::Output {
        SegmentFlags(self.0 | rhs.0)
    }
}

impl BitOrAssign<SegmentFlags> for SegmentFlags {
    fn bitor_assign(&mut self, rhs: SegmentFlags) {
        self.0 |= rhs.0;
    }
}

impl From<SegmentFlags> for u32 {
    fn from(value: SegmentFlags) -> Self {
        value.0
    }
}

impl From<SectionFlags> for SegmentFlags {
    fn from(value: SectionFlags) -> Self {
        let mut flags = SegmentFlags(0);
        flags.0 |= if value.contains(SectionFlags::READ) { SegmentFlags::READ.0 } else { 0 };
        flags.0 |= if value.contains(SectionFlags::WRITE) { SegmentFlags::WRITE.0 } else { 0 };
        flags.0 |= if value.contains(SectionFlags::EXEC) { SegmentFlags::EXEC.0 } else { 0 };
        flags
    }
}

impl fmt::Display for SegmentFlags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut flagstr = String::new();
        if self.0 & Self::READ.0 != 0 {
            flagstr.push_str("R ");
        }
        if self.0 & Self::WRITE.0 != 0 {
            flagstr.push_str("W ");
        }

        if self.0 & Self::EXEC.0 != 0 {
            flagstr.push_str("E ");
        }

        write!(f, "{}", flagstr.trim())
    }
}
