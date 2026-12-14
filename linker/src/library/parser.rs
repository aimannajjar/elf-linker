use std::io::Read;
use std::{fs::File, io::BufReader};

use crate::library::error::LibraryError;
use crate::library::{LibraryMember, LibraryMemberType};

/// LibraryParser implementes parsing, it's internally used by
/// OpenLibraryFile to obtain a concrete Library instance
pub(crate) struct LibraryParser {
    pub(crate) reader: BufReader<File>,
    pub(crate) position: usize,
}

// --------------- LibraryParser Impl --------------------
impl LibraryParser {
    const MAGIC: [u8; 8] = *b"!<arch>\n";

    pub(crate) fn read_header(&mut self) -> Result<(), LibraryError> {
        let mut buf = [0u8; 8];
        self.reader.read_exact(&mut buf)?;
        self.position += Self::MAGIC.len();

        if buf != Self::MAGIC {
            return Err(LibraryError::InvalidMagicHeader);
        }

        Ok(())
    }

    pub(crate) fn read_member(&mut self) -> Result<LibraryMember, LibraryError> {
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
