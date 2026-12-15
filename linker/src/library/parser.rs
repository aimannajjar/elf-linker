use std::io::Read;
use std::{fs::File, io::BufReader};

use indexmap::IndexMap;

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

    pub(crate) fn from_buffer(reader: &'a mut BufReader<File>) -> Self {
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

    pub(crate) fn read_symbol_index(mut self) -> Result<IndexMap<String, Vec<usize>>, LibraryError> {
        let name = ParseUtils::read_line(&mut self.reader)?;

        // TODO: more robust check
        let index = match name.as_str() {
            "/" => Ok(self.parse_symbol_index()?),
            _ => Err(LibraryError::SymbolIndexNotFound),
        }?;

        Ok(index)
    }

    /// Returns an map from symbol_name => (list of offsets)
    /// each offset represents line number where object content starts
    fn parse_symbol_index(&mut self) -> Result<IndexMap<String, Vec<usize>>, LibraryError> {
        let payload_size = ParseUtils::read_ascii_number(&mut self.reader, 2)?;
        log::debug!("symbol index header: payload size: {}", payload_size);
        ParseUtils::advance_line(&mut self.reader)?;

        let n_symbols = ParseUtils::read_ascii_number(&mut self.reader, 2)?;
        log::debug!("symbol index header: n_symbols: {}", n_symbols);
        ParseUtils::advance_line(&mut self.reader)?;

        let offsets = (0..n_symbols)
            .map(|i| {
                let offset = ParseUtils::read_ascii_number(&mut self.reader, 2)
                    .map_err(|e| LibraryError::SymbolIndexOffsetParseError(e))?;
                log::debug!("offset {}: {}", i, offset);

                ParseUtils::advance_line(&mut self.reader)?;
                Ok::<_, LibraryError>(offset)
            })
            .collect::<Result<Vec<_>, _>>()?;

        let names = (0..n_symbols)
            .map(|_| {
                ParseUtils::read_line(&mut self.reader)
                    .map_err(|e| LibraryError::SymbolIndexNameParseError(e))
            })
            .collect::<Result<Vec<_>, _>>()?;

        let mut index = IndexMap::new();
        for i in 0..n_symbols {
            let entry = index.entry(names[i].clone()).or_insert(Vec::new());
            entry.push(offsets[i]);
        }

        Ok(index)
    }
}
