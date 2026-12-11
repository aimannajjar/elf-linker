use std::{fs::File, io};

use crate::object::{
    parser::{ObjectParser, ParseError},
    segment::Segment,
};

mod parser;
mod segment;

#[derive(Debug)]
pub struct ObjectHeader {
    n_segments: usize,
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
    pub segments: Vec<Segment>,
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
}

impl OpenObjectFile {
    pub fn parse(mut self) -> Result<ObjectFile, ParseError> {
        let header = self.parser.read_header()?;

        let segments = (0..header.n_segments)
            .map(|_| self.parser.read_segment())
            .collect::<Result<Vec<_>, _>>()?;

        Ok(ObjectFile {
            header,
            segments,
        })
    }
}
