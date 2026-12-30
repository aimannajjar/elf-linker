use std::{
    fs::File,
    io::{self, BufReader, Read},
};

use crate::utils::{Endianness, read_u32, read_u64};

pub(crate) struct ElfSectionHeader {
    endianness: Endianness,
    entry: ElfSectionHeaderEntry,
}

#[repr(C, packed)]
pub(crate) struct ElfSectionHeaderEntry {
    sh_name: [u8; 4],      /* Section name */
    sh_type: [u8; 4],      /* Section type */
    sh_flags: [u8; 8],     /* Section attributes */
    sh_addr: [u8; 8],      /* Virtual address in memory */
    sh_offset: [u8; 8],    /* Offset in file */
    sh_size: [u8; 8],      /* Size of section */
    sh_link: [u8; 4],      /* Link to other section */
    sh_info: [u8; 4],      /* Miscellaneous information */
    sh_addralign: [u8; 8], /* Address alignment boundary */
    sh_entsize: [u8; 8],   /* Size of entries, if section has table */
}

#[derive(Debug, thiserror::Error)]
pub enum ElfSectionError {
    #[error("i/o error while reading section")]
    IOError(#[from] io::Error),
}

impl ElfSectionHeader {
    #[inline(always)]
    pub(crate) fn from_reader(
        reader: &mut BufReader<File>,
        file_endianness: Endianness,
    ) -> Result<ElfSectionHeader, ElfSectionError> {
        let mut buf = [0u8; size_of::<ElfSectionHeaderEntry>()];
        reader.read_exact(&mut buf)?;

        let entry =
            unsafe { std::ptr::read_unaligned(buf.as_ptr() as *const ElfSectionHeaderEntry) };

        Ok(Self { endianness: file_endianness, entry })
    }

    pub(crate) fn sh_info(&self) -> u32 {
        read_u32!(self.entry.sh_info, self.endianness)
    }

    pub(crate) fn sh_flags(&self) -> u64 {
        read_u64!(self.entry.sh_flags, self.endianness)
    }

    pub(crate) fn offset(&self) -> u64 {
        read_u64!(self.entry.sh_offset, self.endianness)
    }

    pub(crate) fn size(&self) -> u64 {
        read_u64!(self.entry.sh_size, self.endianness)
    }

    pub(crate) fn name_index(&self) -> u32 {
        read_u32!(self.entry.sh_name, self.endianness)
    }

    pub(crate) fn section_type(&self) -> u32 {
        read_u32!(self.entry.sh_type, self.endianness)
    }
}
