use std::{
    fs::File,
    io::{self, BufReader, Read},
};

use crate::{
    elf::abi,
    utils::{Endianness, read_u16, read_u64},
};

/// Direct low-level representation of ELF File Header
/// provides an inteface to correctly read fields based on file endianness
#[derive(Default, Clone, Copy)]
#[repr(packed, C)]
pub(crate) struct ElfHeader {
    ident: [u8; 16],    /* ELF identification */
    elf_type: [u8; 2],  /* Object file type */
    machine: [u8; 2],   /* Machine type */
    version: [u8; 4],   /* Object file version */
    entry: [u8; 8],     /* Entry point address */
    phoff: [u8; 8],     /* Program header offset */
    shoff: [u8; 8],     /* Section header offset */
    flags: [u8; 4],     /* Processor-specific flags */
    ehsize: [u8; 2],    /* ELF header size */
    phentsize: [u8; 2], /* Size of program header entry */
    phnum: [u8; 2],     /* Number of program header entries */
    shentsize: [u8; 2], /* Size of section header entry */
    shnum: [u8; 2],     /* Number of section header entries */
    shstrndx: [u8; 2],  /* Section name string table index */
}

#[derive(Debug, Eq, PartialEq, PartialOrd)]
pub(crate) enum ElfType {
    None,
    Rel,
    Exec,
    Dyn,
}

#[derive(Debug, thiserror::Error)]
pub enum ElfHeaderError {
    #[error("i/o error while parsing ELF header")]
    IOError(#[from] io::Error),
}

impl ElfHeader {
    #[inline(always)]
    pub(crate) fn from_reader(reader: &mut BufReader<File>) -> Result<Self, ElfHeaderError> {
        let mut bytes = [0u8; size_of::<ElfHeader>()];
        reader.read_exact(&mut bytes)?;

        let elf_header = unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const ElfHeader) };
        Ok(elf_header)
    }

    pub(crate) fn is_magic_valid(&self) -> bool {
        self.ident[abi::EI_MAG0..=abi::EI_MAG3] == abi::MAGIC
    }

    pub(crate) fn is_reloctable(&self) -> bool {
        self.elf_type() == ElfType::Rel
    }

    pub(crate) fn magic(&self) -> String {
        String::from_utf8_lossy(&self.ident[abi::EI_MAG0..=abi::EI_MAG3]).to_string()
    }

    pub(crate) fn endianness(&self) -> Endianness {
        match self.ident[abi::EI_DATA] {
            1 => Endianness::Little,
            2 => Endianness::Big,
            _ => panic!("invalid endianness value"),
        }
    }

    pub(crate) fn program_header_size(&self) -> u16 {
        read_u16!(self.phentsize, self.endianness())
    }

    pub(crate) fn section_entry_size(&self) -> u16 {
        read_u16!(self.shentsize, self.endianness())
    }

    pub(crate) fn section_count(&self) -> u16 {
        read_u16!(self.shnum, self.endianness())
    }

    pub(crate) fn section_strtab_index(&self) -> u16 {
        read_u16!(self.shstrndx, self.endianness())
    }

    pub(crate) fn elf_type(&self) -> ElfType {
        let elf_type = read_u16!(self.elf_type, self.endianness());
        match elf_type {
            abi::ET_NONE => ElfType::None,
            abi::ET_REL => ElfType::Rel,
            abi::ET_EXEC => ElfType::Exec,
            abi::ET_DYN => ElfType::Dyn,
            _ => panic!("unsupported elft type: {}", elf_type),
        }
    }

    pub(crate) fn section_header_offset(&self) -> u64 {
        read_u64!(self.shoff, self.endianness())
    }
}
