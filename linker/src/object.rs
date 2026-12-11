mod parser;
mod relocation;
mod section;
mod symbol;

pub use relocation::Relocation;
pub use section::Section;
pub use symbol::Symbol;

use parser::{ObjectParser, ParseError};
use std::{fmt::Display, fs::File, io, rc::Rc};

use crate::object::section::SectionFlags;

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
    pub sections: Vec<Rc<Section>>,
    pub symbols: Vec<Rc<Symbol>>,
    pub relocations: Vec<Rc<Relocation>>,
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

    pub(crate) fn empty() -> Self {
        ObjectFile {
            header: ObjectHeader {
                n_sections: 0,
                n_symbols: 0,
                n_relocations: 0,
            },
            sections: vec![],
            symbols: vec![],
            relocations: vec![],
        }
    }

    pub(crate) fn add_section(&mut self, section: Section) {
        self.sections.push(Rc::new(section));
    }

    // Go through sections and assign aligned addresses
    pub fn allocate_storage(&mut self, alignment: usize) {
        let mut acc = 0;
        for section in self.sections.iter() {
            acc = section.set_address_aligned(acc, alignment);
            acc += section.size();
        }
    }
}

impl Display for ObjectFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Sections:\n")?;
        for s in &self.sections {
            write!(f, "{}\n", *s)?;
        }
        Ok(())
    }
}

impl OpenObjectFile {
    pub fn parse(mut self) -> Result<ObjectFile, ParseError> {
        let header = self.parser.read_header()?;

        let sections = (0..header.n_sections)
            .map(|_| self.parser.read_section())
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|s| Rc::new(s))
            .collect();

        let symbols = (0..header.n_symbols)
            .map(|_| self.parser.read_symbol())
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|s| Rc::new(s))
            .collect();

        let relocations = (0..header.n_relocations)
            .map(|_| self.parser.read_relocation())
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|s| Rc::new(s))
            .collect();

        Ok(ObjectFile {
            header,
            sections,
            symbols,
            relocations,
        })
    }
}
