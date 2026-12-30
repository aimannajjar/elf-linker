use std::{
    io::{self, BufRead, Seek, SeekFrom},
    string::FromUtf8Error,
};

pub(crate) struct ElfStringTable {
    offset: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum ElfStringTableError {
    #[error("i/o error while reading from string table")]
    IOError(#[from] io::Error),

    #[error("error parsing string from string table")]
    InvalidString(#[from] FromUtf8Error),
}

impl ElfStringTable {
    pub(crate) fn new(offset: u64) -> Self {
        ElfStringTable { offset }
    }

    pub(crate) fn read_string(
        &self,
        reader: &mut (impl BufRead + Seek),
        index: u32,
    ) -> Result<String, ElfStringTableError> {
        reader.seek(SeekFrom::Start(self.offset + index as u64))?;

        let mut buf = Vec::new();
        reader.read_until(b'\0', &mut buf)?;

        Ok(String::from_utf8(buf)?.trim_end_matches('\0').into())
    }
}
