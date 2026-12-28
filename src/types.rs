use core::fmt;

#[derive(Debug, Default)]
pub(crate) struct SegmentFlags(u32);

impl SegmentFlags {
    const EXEC: SegmentFlags = SegmentFlags(1);
    const WRITE: SegmentFlags = SegmentFlags(1 << 1);
    const READ: SegmentFlags = SegmentFlags(1 << 2);
}

impl From<SegmentFlags> for u32 {
    fn from(value: SegmentFlags) -> Self {
        value.0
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
