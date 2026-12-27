use std::io::Read;
use std::{fs::File, io::BufReader};

use indexmap::IndexMap;

use crate::archive::{self, MemberHeader};
use crate::library::error::LibraryError;
use crate::utils::ParseUtils;

/// LibraryParser implementes parsing, it's internally used by
/// OpenLibraryFile to obtain a concrete Library instance
/// LibraryParser is intended to be short-lived, it borrows the buffer, parses symbol index
/// and consumes it self to free the reference
pub(crate) struct LibraryParser<'a> {
    pub(crate) reader: &'a mut BufReader<File>,
}

// --------------- LibraryParser Impl --------------------
impl<'a> LibraryParser<'a> {
    const MAGIC: [u8; 8] = *b"!<arch>\n";

    pub(crate) fn from_reader(reader: &'a mut BufReader<File>) -> Self {
        LibraryParser { reader }
    }

    pub(crate) fn read_header(&mut self) -> Result<(), LibraryError> {
        let mut buf = [0u8; 8];
        self.reader.read_exact(&mut buf)?;

        if buf != Self::MAGIC {
            return Err(LibraryError::InvalidMagicHeader);
        }

        Ok(())
    }

    pub(crate) fn read_archive_map(
        mut self,
    ) -> Result<IndexMap<String, Vec<usize>>, LibraryError> {
        let hdr = MemberHeader::from_reader(&mut self.reader)?;
        log::debug!("Reading symbol index whose size is {} bytes", hdr.size()?);
        match hdr.name()? {
            "/SYM64" | "/" => Ok(archive::parse_archive_map(&mut self.reader, hdr.size()?)?),
            _ => Err(LibraryError::SymbolIndexNotFound),
        }
    }
}
