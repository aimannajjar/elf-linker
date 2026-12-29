use std::{
    fs::File,
    io::{self, BufWriter, Read, Seek, SeekFrom, Write},
    path::PathBuf,
};

use indexmap::IndexMap;

use crate::{
    context::LinkContext,
    elf::{header::ElfHeader, segment::ElfProgramHeader},
    layout::Layout,
    parsed::relocation::RelocationType,
    serializer::{FileHeaderBuilder, ProgramHeaderBuilder},
    utils::{self, Endianness},
};

pub(crate) struct Executable {}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ExecutableError {
    #[error("i/o error while writing output object file")]
    IOError(#[from] io::Error),

    #[error("executable entry point is not set")]
    EntryNotSet,

    #[error("executable entry symbol is not found or is undefined")]
    EntryUndefined(String),

    #[error("section size in header larger than actual content")]
    SectionSizeDiscrapency,

    #[error("failed to apply a relocation: unresolved symbol")]
    SymbolUnresolved,

    #[error("BUG: source section not set")]
    NoSource,
}

impl Executable {
    pub(crate) fn write_object(
        path: PathBuf,
        layout: Layout,
        context: &mut LinkContext,
    ) -> Result<(), ExecutableError> {
        let mut file = BufWriter::new(File::create(path)?);

        // Resolve entry symbol
        let entry_ident = layout.entry.as_ref().ok_or(ExecutableError::EntryNotSet)?;
        let entry_symbol = context
            .symbol_table
            .get(entry_ident)
            .ok_or_else(|| ExecutableError::EntryUndefined(entry_ident.clone()))?;

        let entry_symbol = context.symbol(entry_symbol);
        if !entry_symbol.is_defined() {
            return Err(ExecutableError::EntryUndefined(entry_ident.clone()));
        }
        log::debug!("entry symbol is at 0x{:08X}", entry_symbol.value);

        // Write File Header
        file.write_all(
            &FileHeaderBuilder::new()
                .entry(entry_symbol.value)
                .prog_headers_len(layout.segments.iter().filter(|(_, s)| s.size > 0).count())
                .build(Endianness::Little),
        )?;

        // Write Program Headers
        for segment in layout.segments.values() {
            if segment.size == 0 {
                continue;
            }

            log::debug!("inserting segment name '{}' offset {}", segment.name, segment.offset);

            let ph = ProgramHeaderBuilder::new()
                .addr(segment.start)
                .flags(segment.flags)
                .offset(segment.offset)
                .mem_size(segment.size)
                .file_size(segment.size)
                .build(Endianness::Little);

            file.write_all(&ph)?;
        }

        for segment in layout.segments.values() {
            file.seek(SeekFrom::Start(segment.offset))?;

            for section_id in &segment.input_sections {
                let input_section = context
                    .input_sections
                    .get(section_id)
                    .expect("Invalid InputSectionId for this context");

                let reader = &mut context
                    .input_objects
                    .get_mut(section_id.object_id().index())
                    .expect("invalid InputObjectId for this context")
                    .reader;

                reader.seek(SeekFrom::Start(input_section.file_offset))?;
                let mut section_content = vec![0u8; input_section.size as usize];
                reader.read_exact(&mut section_content[..input_section.size as usize])?;

                // apply relocations
                if let Some(relocations) = context.relocations.get(section_id) {
                    for rel in relocations {
                        let sym = context.symbol(&rel.symbol);

                        log::debug!(
                            "applying patch: SYM VALUE {:08X}; ADDEND: {}; OFFSET: {:08X}",
                            sym.value,
                            rel.addend,
                            rel.offset
                        );

                        let p = (input_section.start + rel.offset) as i64;
                        let a = rel.addend;
                        let s = sym.value as i64;

                        match rel.relocation_type {
                            RelocationType::Relative32 => {
                                let patch = s + a - p;
                                let patch = patch as u32;
                                section_content[rel.offset as usize..rel.offset as usize + 4]
                                    .copy_from_slice(&patch.to_le_bytes());
                            }
                            RelocationType::Direct64 => {
                                let patch = s + a;
                                let patch = patch as u32;
                                section_content[rel.offset as usize..rel.offset as usize + 4]
                                    .copy_from_slice(&patch.to_le_bytes());
                            }
                            _ => todo!("non PC32 rela is still WIP"),
                        }
                    }
                }

                let n = file.write(&section_content[..input_section.size as usize])?;
                file.flush()?;
                if n < input_section.size as usize {
                    return Err(ExecutableError::SectionSizeDiscrapency);
                }
                log::debug!("wrote {} bytes from section {}", n, input_section.name);
            }
        }

        Ok(())
    }
}
