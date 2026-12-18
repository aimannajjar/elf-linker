use std::{
    fs::File,
    io::{self, BufReader, Read, Seek, SeekFrom},
};

use crate::utils::{Endianness, read_u32};

#[derive(Debug, thiserror::Error)]
pub(crate) enum ElfSymbolError {
    #[error("i/o error while reading symbol")]
    IOError(#[from] io::Error),
}

pub(crate) struct ElfSymbolTable {
    offset: u64,
    endianness: Endianness,
}

impl ElfSymbolTable {
    pub(crate) fn new(offset: u64, endianness: Endianness) -> Result<Self, ElfSymbolError> {
        Ok(ElfSymbolTable { offset, endianness })
    }

    pub(crate) fn read_entry(
        & self,
        reader: &mut BufReader<File>,
        index: u64,
    ) -> Result<ElfSymbol, ElfSymbolError> {
        reader.seek(SeekFrom::Start(
            self.offset + index * size_of::<ElfSymbolEntry> as u64,
        ))?;
        ElfSymbol::from_reader(reader, self.endianness)
    }

    pub(crate) fn close(self) {}
}

#[repr(C, packed)]
pub(crate) struct ElfSymbol {
    endianness: Endianness,
    entry: ElfSymbolEntry,
}

struct ElfSymbolEntry {
    st_name: [u8; 4],  /* Symbol name */
    st_info: u8,       /* Type and Binding attributes */
    st_other: u8,      /* Reserved */
    st_shndx: [u8; 2], /* Section table index */
    st_value: [u8; 8], /* Symbol value */
    st_size: [u8; 8],  /* Size of object (e.g., common) */
}

impl ElfSymbol {
    #[inline(always)]
    fn from_reader(
        reader: &mut BufReader<File>,
        endianness: Endianness,
    ) -> Result<ElfSymbol, ElfSymbolError> {
        let mut buf = [0u8; size_of::<ElfSymbol>()];
        reader.read_exact(&mut buf)?;

        let entry = unsafe { std::ptr::read_unaligned(buf.as_ptr() as *const ElfSymbolEntry) };

        Ok(ElfSymbol { entry, endianness })
    }

    pub(crate) fn name_index(&self) -> u32 {
        read_u32!(self.entry.st_name, self.endianness)
    }
}
