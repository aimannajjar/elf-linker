mod parser;
mod error;

use std::{
    fs::File,
    io::BufReader,
    path::Path,
};

use indexmap::IndexMap;

use crate::{library::error::LibraryError, object::RelocatableObjectFile};
use crate::library::parser::LibraryParser;

/// Represents a Library whose header has been parsed but not necessarily
/// all member objects and symbols. To read those call respective methods on those struct.
/// To obtain instance of Library, call [Library::open()] which returns [OpenLibraryFile],
/// you can then call [OpenLibraryFile::parse()] to obtain a [Library] instance.
pub struct Library {
    symbol_index: IndexMap<String, Vec<RelocatableObjectFile>>,
}

/// Library Member represent a member of library archive
/// it owns parsed Option<ReloctableObjectFile> which will be None
/// prior to parsing. To keep memory usage light, a LibraryMember
/// is only parsed when it contains a symbol needed during linking
pub(crate) struct LibraryMember {
    offset: usize,
    name: String,
    member_type: LibraryMemberType,
    object_file: Option<RelocatableObjectFile>,
}

pub(crate) enum LibraryMemberType {
    SymbolIndex,
    Object,
}

/// Represents an opened library file that has not yet been parsed
/// call [OpenLibraryFile::parse()] to parse headers and obtain a
/// concrete Library instance from it
pub(crate) struct OpenLibraryFile {
    parser: LibraryParser,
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
        self.parser.read_header()?;

        Ok(Library {
            symbol_index: IndexMap::new(),
        })
    }
}

