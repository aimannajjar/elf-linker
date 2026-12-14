use std::{
    fs::File,
    io::{BufReader, Read},
    num::ParseIntError,
};

pub(crate) fn align_up(addr: usize, alignment: usize) -> usize {
    (addr + (alignment - 1)) & !(alignment - 1)
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("invalid string")]
    StringError(#[from] std::str::Utf8Error),

    #[error("invalid number")]
    InvalidNumber(#[from] ParseIntError),

    #[error("invalid number")]
    IOError(#[from] std::io::Error),
}

pub(crate) struct ParseUtils;

impl ParseUtils {
    pub(crate) fn read_ascii_number(reader: &mut BufReader<File>) -> Result<usize, ParseError> {
        let mut count = [0u8; 2];
        reader.read_exact(&mut count)?;
        let _s = str::from_utf8(&count)?;
        str::from_utf8(&count)?
            .trim()
            .parse::<usize>()
            .map_err(|e| ParseError::InvalidNumber(e))
    }
}
