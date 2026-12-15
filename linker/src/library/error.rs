use std::{io, str::Utf8Error};

use crate::utils::ParseError;

#[derive(Debug, thiserror::Error)]
pub(crate) enum LibraryError {
    #[error("error while opening file: {}", .0)]
    IOError(#[from] io::Error),

    #[error("invalid magic header")]
    InvalidMagicHeader,

    #[error("error parsing string {}", .0)]
    StringError(#[from] Utf8Error),

    #[error("error while parsing")]
    ParseError(#[from] ParseError),

    #[error("could not find symbol index")]
    SymbolIndexNotFound,

    #[error("error while parsing symbol index offset: {}", .0)]
    SymbolIndexOffsetParseError(ParseError),

    #[error("error while parsing symbol index name: {}", .0)]
    SymbolIndexNameParseError(ParseError),
}
