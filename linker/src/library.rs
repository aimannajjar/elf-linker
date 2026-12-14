use std::{
    fs::File, io::{self, BufReader, Read}, path::Path,
};

use indexmap::IndexMap;

use crate::object::RelocatableObjectFile;

/// Represents a Library whose header has been parsed but not necessarily
/// all member objects and symbols. To read those call respective methods on those struct.
/// To obtain instance of Library, call [Library::open()] which returns [OpenLibraryFile],
/// you can then call [OpenLibraryFile::parse()] to obtain a [Library] instance.
pub struct Library {
    symbol_index: IndexMap<String, Vec<RelocatableObjectFile>>,
}

/// Represents an opened library file that has not yet been parsed
/// call [OpenLibraryFile::parse()] to parse headers and obtain a
/// concrete Library instance from it
pub(crate) struct OpenLibraryFile {
    parser: LibraryParser,
}

/// LibraryParser implementes parsing, it's internally used by
/// OpenLibraryFile to obtain a concrete Library instance
struct LibraryParser {
    reader: BufReader<File>,
    position: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error("error while opening file: {}", .0)]
    IOError(#[from] io::Error),

    #[error("invalid magic")]
    InvalidMagicHeader,
}

// --------------- Library Impl ---------------------

impl Library {
    pub(crate) fn open(name: &Path) -> Result<OpenLibraryFile, LibraryError> {
        Ok(OpenLibraryFile {
            parser: LibraryParser {
                reader: BufReader::new(File::open(name)?),
                position: 0,
            },
        })
    }
}

// ------------------ OpenLibraryFile Impl ---------------
impl OpenLibraryFile {
    pub(crate) fn parse(&mut self) -> Result<Library, LibraryError> {
        todo!()
    }
}



// --------------- LibraryParser Impl --------------------
impl LibraryParser {

    const MAGIC: [u8; 8] = *b"!<arch>\n";

    fn read_header(&mut self) -> Result<(), LibraryError> {
        let mut buf = [0u8; 8];
        self.reader.read_exact(&mut buf)?;

        if buf != Self::MAGIC {
            return Err(LibraryError::InvalidMagicHeader);
        }


        Ok(())
    }
}
