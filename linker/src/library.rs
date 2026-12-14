use std::{
    fs::File,
    io::{self, BufReader, Read},
    path::Path,
    str::Utf8Error,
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

    #[error("invalid magic header")]
    InvalidMagicHeader,

    #[error("error parsing string {}", .0)]
    StringError(#[from] Utf8Error),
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

// --------------- LibraryParser Impl --------------------
impl LibraryParser {
    const MAGIC: [u8; 8] = *b"!<arch>\n";

    fn read_header(&mut self) -> Result<(), LibraryError> {
        let mut buf = [0u8; 8];
        self.reader.read_exact(&mut buf)?;
        self.position += Self::MAGIC.len();

        if buf != Self::MAGIC {
            return Err(LibraryError::InvalidMagicHeader);
        }

        Ok(())
    }

    fn read_member(&mut self) -> Result<LibraryMember, LibraryError> {
        let mut buf = [0u8; 16];
        self.reader.read_exact(&mut buf)?;
        let name = str::from_utf8(&buf)?;
        let mut member_type = LibraryMemberType::Object;

        // TODO: more robust check
        if name.starts_with("/") {
            member_type = LibraryMemberType::Object;
        }

        Ok(LibraryMember {
            name: name.into(),
            member_type,
            offset: 0,
            object_file: None,
        })
    }
}
