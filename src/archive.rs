//! Abstracts low-level archive data representation and parsing

use std::{
    ffi::{CStr, FromBytesUntilNulError}, fs::File, io::{self, BufRead, BufReader, Read}, num::ParseIntError, str::Utf8Error,
};

use anyhow::Result;
use indexmap::IndexMap;

#[repr(packed, C)]
pub(crate) struct MemberHeader {
    name: [u8; 16],
    date: [u8; 12],
    uid: [u8; 6],
    gid: [u8; 6],
    mode: [u8; 8],
    size: [u8; 10],
    fmag: [u8; 2],
}

pub(crate) struct SymbolIndex {
    n_symbols: u32,
    offsets: Vec<u32>,
    symbols: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ArchiveError {
    #[error("i/o error while reading archive")]
    IOError(#[from] io::Error),

    #[error("string error")]
    StringError(#[from] Utf8Error),

    #[error("member names must start with / and end with /: {}", .0)]
    ArchiveMemberNameError(String),

    #[error("could not parse ASCII number in archive header")]
    NumberParseError(#[from] ParseIntError),

    #[error("error reading c string in header")]
    CStringError(#[from] FromBytesUntilNulError),

    #[error("number of symbols does not match offsets")]
    SymbolIndexError,
}

impl MemberHeader {
    pub(crate) fn from_reader(reader: &mut BufReader<File>) -> Result<Self, ArchiveError> {
        let mut buf = [0u8; size_of::<MemberHeader>()];
        reader.read_exact(&mut buf)?;

        let hdr = unsafe { std::ptr::read_unaligned(buf.as_ptr() as *const MemberHeader) };

        Ok(hdr)
    }

    pub(crate) fn name(&self) -> Result<&str, ArchiveError> {
        let name = str::from_utf8(&self.name)?;
        let mut slashes = name.match_indices('/');

        match (slashes.next(), slashes.next()) {
            (Some((0, _)), Some((end, _))) => Ok(&name[0..end]),
            (Some((0, _)), None) => Ok(&name[0..1]),
            _ => Err(ArchiveError::ArchiveMemberNameError(name.into())),
        }
    }

    pub(crate) fn size(&self) -> Result<usize, ArchiveError> {
        let size = str::from_utf8(&self.size)?;
        Ok(size.trim().parse::<usize>()?)
    }
}

pub(crate) fn parse_archive_map(
    reader: &mut BufReader<File>,
    size: usize,
) -> Result<IndexMap<String, Vec<usize>>, ArchiveError> {
    let mut map = IndexMap::new();
    let mut buf = reader.take(size as u64);
    // n_symbols
    let mut bytes = [0u8; 4];
    buf.read_exact(&mut bytes)?;
    let n_symbols: u32 = u32::from_be_bytes(bytes);
    log::debug!("number of symbols in archive map is {}", n_symbols);

    // offsets vector
    let offsets = (0..n_symbols)
        .map(|_| {
            buf.read_exact(&mut bytes)?;
            Ok::<_, io::Error>(u32::from_be_bytes(bytes))
        })
        .collect::<Result<Vec<u32>, _>>()?;

    // TODO: improve perf
    // symbols to index
    for i in 0..n_symbols {
        let mut sbuf = Vec::new();
        buf.read_until(b'\0', &mut sbuf)?;

        let symbol = CStr::from_bytes_until_nul(&sbuf)?.to_str()?;
        let providers: &mut Vec<usize> = map.entry(symbol.to_string()).or_default();
        log::debug!("found symbol '{}'", symbol);
        providers.push(
            *offsets
                .get(i as usize)
                .ok_or(ArchiveError::SymbolIndexError)? as usize
        );
    }

    Ok(map)
}
