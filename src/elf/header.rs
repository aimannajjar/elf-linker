use std::{
    fs::File,
    io::{self, BufReader, Read},
};

use crate::utils::{Endianness, read_u16, read_u64};

#[allow(dead_code)]
struct Elf64Sword(i32);

#[allow(dead_code)]
struct Elf64Xword(u64);

#[allow(dead_code)]
struct Elf64Sxword(i64);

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
pub(crate) enum ElfHeaderError {
    #[error("i/o error while parsing ELF header")]
    IOError(#[from] io::Error),
}

#[allow(dead_code)]
impl ElfHeader {
    // ELF Magic
    pub(crate) const MAGIC: [u8; 4] = *b"\x7fELF";

    // ELF Version
    pub(crate) const EV_CURRENT: u32 = 1;

    // Machine types
    pub(crate) const EM_X86_64: u16 = 62;

    // Identity Field Indexes
    pub(crate) const EI_MAG0: usize = 0;
    pub(crate) const EI_MAG1: usize = 1;
    pub(crate) const EI_MAG2: usize = 2;
    pub(crate) const EI_MAG3: usize = 3;
    pub(crate) const EI_CLASS: usize = 4;
    pub(crate) const EI_DATA: usize = 5;
    pub(crate) const EI_VERSION: usize = 6;
    pub(crate) const EI_OSABI: usize = 7;
    pub(crate) const EI_ABIVERSION: usize = 8;
    pub(crate) const EI_PAD: usize = 9;
    pub(crate) const EI_NIDENT: usize = 16;

    // ELF Types
    pub(crate) const ET_NONE: u16 = 0;
    pub(crate) const ET_REL: u16 = 1;
    pub(crate) const ET_EXEC: u16 = 2;
    pub(crate) const ET_DYN: u16 = 3;

    // ELF File Classes
    pub(crate) const ELFCLASS32: u8 = 1;
    pub(crate) const ELFCLASS64: u8 = 2;

    // Data encodings
    pub(crate) const ELFDATA2LSB: u8 = 1;
    pub(crate) const ELFDATA2MSB: u8 = 2;

    // OS/ABIs
    pub(crate) const ELFOSABI_SYSV: u8 = 0;

    pub(crate) fn empty() -> ElfHeader {
        Self::default()
    }

    #[inline(always)]
    pub(crate) fn from_reader(reader: &mut BufReader<File>) -> Result<Self, ElfHeaderError> {
        let mut bytes = [0u8; size_of::<ElfHeader>()];
        reader.read_exact(&mut bytes)?;

        let elf_header = unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const ElfHeader) };
        Ok(elf_header)
    }

    pub(crate) fn is_magic_valid(&self) -> bool {
        self.ident[Self::EI_MAG0..=Self::EI_MAG3] == Self::MAGIC
    }

    pub(crate) fn is_reloctable(&self) -> bool {
        self.elf_type() == ElfType::Rel
    }

    pub(crate) fn magic(&self) -> String {
        String::from_utf8_lossy(&self.ident[Self::EI_MAG0..=Self::EI_MAG3]).to_string()
    }

    pub(crate) fn elf_header_size(&self) -> u16 {
        read_u16!(self.ehsize, self.endianness())
    }

    pub(crate) fn class(&self) -> u8 {
        self.ident[Self::EI_CLASS]
    }

    pub(crate) fn version(&self) -> u8 {
        self.ident[Self::EI_VERSION]
    }

    pub(crate) fn endianness(&self) -> Endianness {
        match self.ident[Self::EI_DATA] {
            1 => Endianness::Little,
            2 => Endianness::Big,
            _ => panic!("invalid endianness value"),
        }
    }

    pub(crate) fn program_header_offset(&self) -> u64 {
        read_u64!(self.phoff, self.endianness())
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

    pub(crate) fn osabi(&self) -> u8 {
        self.ident[Self::EI_OSABI]
    }

    pub(crate) fn elf_type(&self) -> ElfType {
        let elf_type = read_u16!(self.elf_type, self.endianness());
        match elf_type {
            Self::ET_NONE => ElfType::None,
            Self::ET_REL => ElfType::Rel,
            Self::ET_EXEC => ElfType::Exec,
            Self::ET_DYN => ElfType::Dyn,
            _ => panic!("unsupported elft type: {}", elf_type),
        }
    }

    pub(crate) fn section_header_offset(&self) -> u64 {
        read_u64!(self.shoff, self.endianness())
    }
}
