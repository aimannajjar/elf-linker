pub(crate) mod error;
mod parser;

use std::fmt;
use std::rc::Rc;
use std::{fs::File, io::BufReader, path::Path};

use indexmap::IndexMap;

use crate::library::parser::LibraryParser;
use crate::{library::error::LibraryError, object::RelocatableObjectFile};

/// Represents a Library whose header has been parsed but not necessarily
/// all member objects and symbols. To read those call respective methods on those struct.
/// To obtain instance of Library, call [Library::open()] which returns [OpenLibraryFile],
/// you can then call [OpenLibraryFile::parse()] to obtain a [Library] instance.
pub struct Library {
    symbol_index: LibraryMemberPayload,
}

/// Library Member represent a member of library archive
/// it owns parsed Option<ReloctableObjectFile> which will be None
/// prior to parsing. To keep memory usage light, a LibraryMember
/// is only parsed when it contains a symbol needed during linking
pub(crate) struct LibraryMember {
    name: String,
    payload: LibraryMemberPayload,
    object_cache: IndexMap<usize, Rc<RelocatableObjectFile>>,
}

pub(crate) enum LibraryMemberPayload {
    Object(RelocatableObjectFile),
    SymbolIndex(IndexMap<String, Vec<usize>>),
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
            },
        })
    }

    pub(crate) fn symbol_index(&self) -> &IndexMap<String, Vec<usize>> {
        if let LibraryMemberPayload::SymbolIndex(ref index) = self.symbol_index {
            return index;
        }

        // unreachable because Library is only obtained via OpenLibraryFile::parse
        // which fails if it fails to populate symbol index
        unreachable!()
    }

    //
    pub(crate) fn get_object_at(
        &self,
        offset: usize,
    ) -> Result<Rc<RelocatableObjectFile>, LibraryError> {
        todo!()
    }
}

impl fmt::Display for Library {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let LibraryMemberPayload::SymbolIndex(ref index) = self.symbol_index {
            write!(f, "SYMBOL INDEX (name: [offsets,])\n")?;
            for (name, offsets) in index {
                write!(f, "{:8}\t{:?}\n", name, offsets)?;
            }
        }
        Ok(())
    }
}

// ------------------ OpenLibraryFile Impl ---------------
impl OpenLibraryFile {
    pub(crate) fn parse(&mut self) -> Result<Library, LibraryError> {
        self.parser.read_header()?;

        // read symbol index
        let symbol_index = match self.parser.read_member()? {
            e if let LibraryMemberPayload::SymbolIndex(_) = e.payload => Ok(e.payload),
            _ => Err(LibraryError::SymbolIndexNotFound),
        }?;

        Ok(Library { symbol_index })
    }
}
