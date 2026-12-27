pub(crate) mod error;
mod parser;

use std::fmt;
use std::rc::Rc;
use std::{fs::File, io::BufReader, path::Path};

use indexmap::IndexMap;

use crate::{
    library::{error::LibraryError, parser::LibraryParser},
    object::RelocatableObject,
};

/// Represents a Library whose header has been parsed but not necessarily
/// all member objects and symbols. To read those call respective methods on those struct.
/// To obtain instance of Library, call [Library::open()] which returns [OpenLibraryFile],
/// you can then call [OpenLibraryFile::parse()] to obtain a [Library] instance.
pub struct Library {
    pub(crate) symbol_index: IndexMap<String, Vec<usize>>,
    object_cache: IndexMap<usize, Rc<RelocatableObject>>,
    reader: BufReader<File>,
}

/// Represents an opened library file that has not yet been parsed
/// call [OpenLibraryFile::parse()] to parse headers and obtain a
/// concrete Library instance from it
pub(crate) struct OpenLibraryFile {
    reader: BufReader<File>,
}

// --------------- Library Impl ---------------------
impl Library {
    pub(crate) fn open(name: &Path) -> Result<OpenLibraryFile, LibraryError> {
        Ok(OpenLibraryFile {
            reader: BufReader::new(File::open(name)?),
        })
    }

    //
    pub(crate) fn get_object_at(
        &mut self,
        _offset: usize,
    ) -> Result<Rc<RelocatableObject>, LibraryError> {
        todo!()
        // match self.object_cache.contains_key(&offset) {
        //     true => Ok(self.object_cache.get(&offset).unwrap().clone()),
        //     false => {
        //         let object =RelocatableObject::from_offset(
        //             "",
        //             &mut self.reader,
        //             offset as u64 + 2, // advance two more lines to skip header
        //         )?.clone();
        //         self.object_cache.insert(offset, object.clone());
        //         Ok(object)
        //     }
        // }
    }
}

impl fmt::Display for Library {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SYMBOL INDEX (name, objects count):\n")?;
        for (name, offsets) in &self.symbol_index {
            write!(f, "{:8}\t{}\n", name, offsets.len())?;
        }
        Ok(())
    }
}

// ------------------ OpenLibraryFile Impl ---------------
impl OpenLibraryFile {
    pub(crate) fn parse(mut self) -> Result<Library, LibraryError> {
        let mut parser = LibraryParser::from_reader(&mut self.reader);

        parser.read_header()?;
        let symbol_index = parser.read_archive_map()?;

        Ok(Library {
            symbol_index,
            object_cache: IndexMap::new(),
            reader: self.reader,
        })
    }
}
