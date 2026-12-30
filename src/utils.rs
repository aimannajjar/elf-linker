macro_rules! read_u16 {
    ($field:expr, $e:expr) => {{
        use crate::utils::Endianness;
        if $e == Endianness::Little {
            u16::from_le_bytes($field)
        } else {
            u16::from_be_bytes($field)
        }
    }};
}
pub(crate) use read_u16;

macro_rules! read_u32 {
    ($field:expr, $e:expr) => {{
        use crate::utils::Endianness;
        if $e == Endianness::Little {
            u32::from_le_bytes($field)
        } else {
            u32::from_be_bytes($field)
        }
    }};
}
pub(crate) use read_u32;

macro_rules! read_i64 {
    ($field:expr, $e:expr) => {{
        use crate::utils::Endianness;
        if $e == Endianness::Little {
            i64::from_le_bytes($field)
        } else {
            i64::from_be_bytes($field)
        }
    }};
}
pub(crate) use read_i64;

macro_rules! read_u64 {
    ($field:expr, $e:expr) => {{
        use crate::utils::Endianness;
        if $e == Endianness::Little {
            u64::from_le_bytes($field)
        } else {
            u64::from_be_bytes($field)
        }
    }};
}
pub(crate) use read_u64;

pub(crate) fn align_up(addr: u64, alignment: u64) -> u64 {
    (addr + (alignment - 1)) & !(alignment - 1)
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub(crate) enum Endianness {
    Little,
    Big,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("invalid string")]
    StringError(#[from] std::str::Utf8Error),

    #[error("invalid number")]
    IOError(#[from] std::io::Error),
}
