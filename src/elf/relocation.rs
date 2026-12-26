use std::{
    fs::File,
    io::{self, BufReader, Read},
};

use crate::utils::{Endianness, read_u64};

pub(crate) struct ElfRel {
    inner: ElfRelInner,
    endian: Endianness,
}

pub(crate) struct ElfRela {
    inner: ElfRelaInner,
    endian: Endianness,
}

#[repr(packed, C)]
pub(crate) struct ElfRelInner {
    r_offset: [u8; 8],
    r_info: [u8; 8],
}

#[repr(packed, C)]
pub(crate) struct ElfRelaInner {
    r_offset: [u8; 8],
    r_info: [u8; 8],
    r_addend: [u8; 8],
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ElfRelError {
    #[error("i/o error while realding relocation")]
    IOError(#[from] io::Error),
}

impl ElfRela {
    pub(crate) fn from_reader(
        reader: &mut BufReader<File>,
        endian: Endianness,
    ) -> Result<ElfRela, ElfRelError> {
        let mut buf = [0u8; size_of::<ElfRela>()];
        reader.read_exact(&mut buf)?;
        let inner = unsafe { std::ptr::read_unaligned(buf.as_ptr() as *const ElfRelaInner) };
        Ok(ElfRela { inner, endian })
    }

    pub(crate) fn offset(&self) -> u64 {
        read_u64!(self.inner.r_offset, self.endian)
    }

    pub(crate) fn sym_index(&self) -> u32 {
        let info = read_u64!(self.inner.r_info, self.endian);
        (info >> 32).try_into().unwrap()
    }

    pub(crate) fn rel_type(&self) -> u32 {
        let info = read_u64!(self.inner.r_info, self.endian);
        (info & 0xffffffff).try_into().unwrap()
    }

    pub(crate) fn addend(&self) -> u64 {
        read_u64!(self.inner.r_addend, self.endian)
    }
}

impl ElfRel {
    pub(crate) fn from_reader(
        reader: &mut BufReader<File>,
        endian: Endianness,
    ) -> Result<ElfRel, ElfRelError> {
        let mut buf = [0u8; size_of::<ElfRel>()];
        reader.read_exact(&mut buf)?;
        let inner = unsafe { std::ptr::read_unaligned(buf.as_ptr() as *const ElfRelInner) };
        Ok(ElfRel { inner, endian })
    }

    pub(crate) fn offset(&self) -> u64 {
        read_u64!(self.inner.r_offset, self.endian)
    }

    pub(crate) fn sym_index(&self) -> u32 {
        let info = read_u64!(self.inner.r_info, self.endian);
        (info >> 32).try_into().unwrap()
    }

    pub(crate) fn rel_type(&self) -> u32 {
        let info = read_u64!(self.inner.r_info, self.endian);
        (info & 0xffffffff).try_into().unwrap()
    }
}
