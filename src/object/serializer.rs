//! This module converts the higher-level abstractions into Elf structures

use crate::{
    elf::{header::ElfHeader, section::ElfSectionHeaderEntry, segment::ElfProgramHeader},
    object::segment::SegmentFlags,
    utils::Endianness,
};

macro_rules! write_int {
    ($buf:expr, $value:expr, $endian:expr) => {{
        let bytes = match $endian {
            Endianness::Little => ($value).to_le_bytes(),
            Endianness::Big => ($value).to_be_bytes(),
        };
        ($buf).copy_from_slice(&bytes);
    }};
}

// -------------- File Header ---------------/
#[derive(Debug, Default)]
pub(crate) struct FileHeaderBuilder {
    entry: u64,
    prog_headers_len: u16,
}

impl FileHeaderBuilder {
    pub(crate) fn new() -> Self {
        FileHeaderBuilder::default()
    }

    pub(crate) fn entry(mut self, entry: u64) -> Self {
        self.entry = entry;
        self
    }

    pub(crate) fn prog_headers_len(mut self, len: usize) -> Self {
        self.prog_headers_len = len as u16;
        self
    }

    pub(crate) fn build(self, endian: Endianness) -> [u8; size_of::<ElfHeader>()] {
        let mut bytes = [0u8; size_of::<ElfHeader>()];

        // ident field
        bytes[ElfHeader::EI_MAG0] = b'\x7f';
        bytes[ElfHeader::EI_MAG1] = b'E';
        bytes[ElfHeader::EI_MAG2] = b'L';
        bytes[ElfHeader::EI_MAG3] = b'F';
        bytes[ElfHeader::EI_CLASS] = ElfHeader::ELFCLASS64;
        bytes[ElfHeader::EI_DATA] = match endian {
            Endianness::Little => ElfHeader::ELFDATA2LSB,
            Endianness::Big => ElfHeader::ELFDATA2MSB,
        };
        bytes[ElfHeader::EI_VERSION] = 1;
        bytes[ElfHeader::EI_OSABI] = ElfHeader::ELFOSABI_SYSV;
        bytes[ElfHeader::EI_ABIVERSION] = 0;
        bytes[ElfHeader::EI_PAD..ElfHeader::EI_NIDENT]
            .copy_from_slice(&[0u8; ElfHeader::EI_NIDENT - ElfHeader::EI_PAD]);

        write_int!(&mut bytes[16..18], ElfHeader::ET_EXEC, endian); /* e_type */
        write_int!(&mut bytes[18..20], ElfHeader::EM_X86_64, endian);
        write_int!(&mut bytes[20..24], ElfHeader::EV_CURRENT, endian);
        write_int!(&mut bytes[24..32], self.entry, endian);
        write_int!(&mut bytes[32..40], size_of::<ElfHeader>(), endian); /* phoff*/
        write_int!(&mut bytes[40..48], 0u64, endian);
        write_int!(&mut bytes[48..52], 0u32, endian);
        write_int!(&mut bytes[52..54], size_of::<ElfHeader>() as u16, endian);
        write_int!(
            &mut bytes[54..56],
            size_of::<ElfProgramHeader>() as u16,
            endian
        ); /* phentsize */
        write_int!(&mut bytes[56..58], self.prog_headers_len, endian);
        write_int!(
            &mut bytes[58..60],
            size_of::<ElfSectionHeaderEntry>() as u16,
            endian
        );
        write_int!(&mut bytes[60..62], 0u16, endian);
        write_int!(&mut bytes[62..64], 0u16, endian);

        bytes
    }
}

// ---------- Program Headers -------------/
#[derive(Debug, Default)]
pub(crate) struct ProgramHeaderBuilder {
    flags: u32,
    offset: u64,
    addr: u64,
    file_size: u64,
    mem_size: u64,
}

impl ProgramHeaderBuilder {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn flags(mut self, flags: SegmentFlags) -> Self {
        self.flags = flags.into();
        self
    }

    pub(crate) fn offset(mut self, offset: u64) -> Self {
        self.offset = offset;
        self
    }

    pub(crate) fn addr(mut self, addr: u64) -> Self {
        self.addr = addr;
        self
    }

    pub(crate) fn file_size(mut self, file_size: u64) -> Self {
        self.file_size = file_size;
        self
    }

    pub(crate) fn mem_size(mut self, mem_size: u64) -> Self {
        self.mem_size = mem_size;
        self
    }

    pub(crate) fn build(self, endian: Endianness) -> [u8; size_of::<ElfProgramHeader>()] {
        let mut bytes = [0u8; size_of::<ElfProgramHeader>()];
        write_int!(&mut bytes[..4], ElfProgramHeader::PT_LOAD, endian);
        write_int!(&mut bytes[4..8], self.flags, endian);
        write_int!(&mut bytes[8..16], self.offset, endian);
        write_int!(&mut bytes[16..24], self.addr, endian);
        write_int!(&mut bytes[32..40], self.file_size, endian);
        write_int!(&mut bytes[40..48], self.mem_size, endian);
        write_int!(&mut bytes[48..56], ElfProgramHeader::ALIGN, endian);
        bytes
    }
}
