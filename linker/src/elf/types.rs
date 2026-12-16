use std::{
    fs::File,
    io::{BufReader, Read},
    mem::MaybeUninit,
};

use crate::utils::{self, Endianness};

#[allow(dead_code)]
struct Elf64Sword(i32);

#[allow(dead_code)]
struct Elf64Xword(u64);

#[allow(dead_code)]
struct Elf64Sxword(i64);

#[allow(dead_code)]
#[derive(Default, Clone, Copy)]
#[repr(C)]
pub(crate) struct RawElfHeader {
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

pub(crate) enum ElfType {
    None,
    Rel,
    Exec,
    Dyn,
}

macro_rules! read_u16 {
    ($field:expr, $e:expr) => {{
        use utils::Endianness;
        if $e == Endianness::Little {
            u16::from_le_bytes($field)
        } else {
            u16::from_be_bytes($field)
        }
    }};
}

#[allow(dead_code)]
struct ElfIdent([u8; 16]);

#[derive(Debug, thiserror::Error)]
pub(crate) enum ElfHeaderError {}

#[allow(dead_code)]
impl RawElfHeader {
    // Identity Field Indexes
    const EL_MAG0: usize = 0;
    const EL_MAG1: usize = 1;
    const EL_MAG2: usize = 2;
    const EL_MAG3: usize = 3;
    const EI_CLASS: usize = 4;
    const EI_DATA: usize = 5;
    const EI_VERSION: usize = 6;
    const EI_OSABI: usize = 7;
    const EI_ABIVERSION: usize = 8;
    const EI_PAD: usize = 9;
    const EI_NIDENT: usize = 16;

    // ELF Types
    const ET_NONE: u16 = 0;
    const ET_REL: u16 = 1;
    const ET_EXEC: u16 = 2;
    const ET_DYN: u16 = 3;

    pub(crate) fn empty() -> RawElfHeader {
        Self::default()
    }

    pub(crate) fn from_reader(reader: &mut BufReader<File>) -> Result<Self, ElfHeaderError> {
        let mut elf_header = Self::empty();
        let mut bytes = [0u8; size_of::<RawElfHeader>()];
        reader.read(&mut bytes);

        let elf_header =
            unsafe { *(std::ptr::read_unaligned(bytes.as_ptr()) as *const RawElfHeader) };

        Ok(elf_header)
    }

    pub(crate) fn magic(&self) -> String {
        String::from_utf8_lossy(&self.ident[Self::EL_MAG0..=Self::EL_MAG3]).to_string()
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
}
