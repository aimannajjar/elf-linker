mod parser;
mod relocation;
mod section;
mod symbol;

pub use relocation::Relocation;
pub use section::Section;
pub use symbol::Symbol;

use parser::{ObjectParser, ParseError};
use std::{fs::File, io};

#[derive(Debug)]
pub struct ObjectHeader {
    n_sections: usize,
    n_symbols: usize,
    n_relocations: usize,
}

impl ObjectHeader {
    const MAGIC: [u8; 4] = *b"LINK";
    const MAGIC_LENGTH: usize = ObjectHeader::MAGIC.len();
}

#[derive(Debug)]
pub struct ObjectFile {
    pub header: ObjectHeader,
    pub sections: Vec<Section>,
    pub symbols: Vec<Symbol>,
    pub relocations: Vec<Relocation>,
}

#[derive(Debug, thiserror::Error)]
pub enum ObjectFileError {
    #[error("Could not open file")]
    OpenError(#[from] io::Error),
}

pub struct OpenObjectFile {
    parser: ObjectParser,
}

impl ObjectFile {
    pub fn open(filename: &str) -> Result<OpenObjectFile, ObjectFileError> {
        let file = File::open(filename)?;
        let parser = ObjectParser::new(file);
        Ok(OpenObjectFile { parser })
    }

    // Go through sections and assign aligned addresses
    pub fn allocate_storage(&mut self, alignment: usize) {
        let mut acc  = 0;

        for section in self.sections.iter_mut() {
            acc = (acc + (alignment-1)) & !(alignment-1);
            section.addr.replace(acc);
            acc += section.len;
        }
    }
}

impl OpenObjectFile {
    pub fn parse(mut self) -> Result<ObjectFile, ParseError> {
        let header = self.parser.read_header()?;

        let sections = (0..header.n_sections)
            .map(|_| self.parser.read_section())
            .collect::<Result<Vec<_>, _>>()?;

        let symbols = (0..header.n_symbols)
            .map(|_| self.parser.read_symbol())
            .collect::<Result<Vec<_>, _>>()?;

        let relocations = (0..header.n_relocations)
            .map(|_| self.parser.read_relocation())
            .collect::<Result<Vec<_>, _>>()?;

        Ok(ObjectFile {
            header,
            sections,
            symbols,
            relocations,
        })
    }
}
