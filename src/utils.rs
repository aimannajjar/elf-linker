use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
};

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

    #[error("invalid number: {}", .0)]
    InvalidNumber(String),

    #[error("invalid number")]
    IOError(#[from] std::io::Error),
}

pub(crate) struct ParseUtils;

impl ParseUtils {
    const MAX_ASCII_NUM_LEN: usize = 2;

    #[inline(always)]
    pub(crate) fn read_ascii_number(
        reader: &mut BufReader<File>,
        len_bytes: usize,
    ) -> Result<usize, ParseError> {
        assert!(len_bytes <= Self::MAX_ASCII_NUM_LEN);
        let mut count = [0u8; Self::MAX_ASCII_NUM_LEN];
        reader.read_exact(&mut count[..len_bytes])?;
        let s = str::from_utf8(&count[..len_bytes])?;
        s.trim()
            .parse::<usize>()
            .map_err(|_| ParseError::InvalidNumber(s.to_string()))
    }

    /// Read full line and discards comments (e.g. first ; and remainder)
    pub(crate) fn read_line(reader: &mut BufReader<File>) -> Result<String, ParseError> {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        line.truncate(line.find([' ', ';']).unwrap_or(line.len()));
        Ok(line)
    }

    /// Consumes the remainder of the line the cursor is currently at
    pub(crate) fn advance_line(reader: &mut BufReader<File>) -> Result<usize, ParseError> {
        let mut _sink = String::new();
        Ok(reader.read_line(&mut _sink)?)
    }
}
