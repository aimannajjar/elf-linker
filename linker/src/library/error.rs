use std::{io, str::Utf8Error};

#[derive(Debug, thiserror::Error)]
pub(crate) enum LibraryError {
    #[error("error while opening file: {}", .0)]
    IOError(#[from] io::Error),

    #[error("invalid magic header")]
    InvalidMagicHeader,

    #[error("error parsing string {}", .0)]
    StringError(#[from] Utf8Error),
}
