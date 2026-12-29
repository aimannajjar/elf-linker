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
pub(crate) enum ElfSectionError {
    #[error("i/o error while reading section")]
    IOError(#[from] io::Error),
}

#[allow(dead_code)]
impl ElfSectionHeader {
    /* Section Header Types */
    pub(crate) const SHT_NULL: u32 = 0;
    pub(crate) const SHT_PROGBITS: u32 = 1;
    pub(crate) const SHT_SYMTAB: u32 = 2;
    pub(crate) const SHT_STRTAB: u32 = 3;
    pub(crate) const SHT_RELA: u32 = 4;
    pub(crate) const SHT_HASH: u32 = 5;
    pub(crate) const SHT_DYNAMIC: u32 = 6;
    pub(crate) const SHT_NOTE: u32 = 7;
    pub(crate) const SHT_NOBITS: u32 = 8;
    pub(crate) const SHT_REL: u32 = 9;
    pub(crate) const SHT_SHLIB: u32 = 10;
    pub(crate) const SHT_DYNSYM: u32 = 11;
    pub(crate) const SHT_LOOS: u32 = 0x60000000;
    pub(crate) const SHT_HIOS: u32 = 0x6FFFFFFF;
    pub(crate) const SHT_LOPROC: u32 = 0x70000000;
    pub(crate) const SHT_HIPROC: u32 = 0x7FFFFFFF;

    /* Special Section Indices  */
    pub(crate) const SHN_UNDEF: u16 = 0; /* Used to mark an undefined or meaningless section reference */
    pub(crate) const SHN_ABS: u16 = 0xFFF1; /* Indicates that the corresponding reference is an absolute value */
    pub(crate) const SHN_COMMON: u16 = 0xFFF2; /* Indicates a symbol that has been declared as a common block (Fortran COMMON or C tentative declaration) */

    /* Section Header Flags */
    pub(crate) const SHF_WRITE: u64 = 0x1; /* Section contains writable data */
    pub(crate) const SHF_ALLOC: u64 = 0x2; /* Section is allocated in memory image of program */
    pub(crate) const SHF_EXECINSTR: u64 = 0x4; /* Section contains executable instructions */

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
