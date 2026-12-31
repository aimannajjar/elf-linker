#![allow(dead_code)] // WIP

pub(crate) mod error;
mod parser;

use std::fmt;
use std::io::{Cursor, SeekFrom};

use indexmap::IndexMap;

use crate::archive::MemberHeader;
use crate::library::error::LibraryError;
use crate::library::parser::LibraryParser;
use crate::parsed::ParsedInputObject;
use crate::types::ObjectReader;

/// Represents a Library whose header has been parsed but not necessarily
/// all member objects and symbols. To read those call respective methods on those struct.
/// To obtain instance of Library, call [Library::open()] which returns [OpenLibraryFile],
/// you can then call [OpenLibraryFile::parse()] to obtain a [Library] instance.
pub struct Library {
    pub(crate) symbol_index: IndexMap<String, Vec<u64>>,
    reader: Box<dyn ObjectReader>,
}

// --------------- Library Impl ---------------------
impl Library {
    pub(crate) fn from_reader(
        mut reader: impl ObjectReader + 'static,
    ) -> Result<Library, LibraryError> {
        let mut parser = LibraryParser::from_reader(&mut reader);

        parser.read_header()?;
        let symbol_index = parser.read_archive_map()?;

        Ok(Library { symbol_index, reader: Box::new(reader) })
    }

    pub(crate) fn get_object_at(&mut self, offset: u64) -> Result<ParsedInputObject, LibraryError> {
        self.reader.seek(SeekFrom::Start(offset))?;
        let hdr = MemberHeader::from_reader(&mut self.reader)?;
        let sz = hdr.size()?;
        let mut buf = vec![0u8; sz];
        self.reader.read_exact(&mut buf)?;
        let object = ParsedInputObject::from_reader(Cursor::new(buf))?;
        Ok(object)
    }
}

impl fmt::Display for Library {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "SYMBOL INDEX (name, objects count):")?;
        for (name, offsets) in &self.symbol_index {
            writeln!(f, "{:8}\t{}", name, offsets.len())?;
        }
        Ok(())
    }
}
