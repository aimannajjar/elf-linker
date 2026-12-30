#![allow(dead_code)] /* WIP */

use std::{io, str::Utf8Error};

use crate::{archive::ArchiveError, parsed::error::ParseObjectError, utils::ParseError};

#[derive(Debug, thiserror::Error)]
pub(crate) enum LibraryError {
    #[error("error while opening file: {}", .0)]
    IOError(#[from] io::Error),

    #[error("archive error")]
    ArchiveError(#[from] ArchiveError),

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

    #[error("error while reading library member object")]
    ReadObjectError(#[from] ParseObjectError),
}
