use std::{
    fs::File,
    io::{self, Write, Seek, BufWriter},
    path::PathBuf,
};

use indexmap::IndexMap;

use crate::{context::LinkContext, elf::{header::ElfHeader, segment::ElfProgramHeader}, layout::Layout, serializer::{FileHeaderBuilder, ProgramHeaderBuilder}, utils::{self, Endianness}};

struct Executable {}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ExecutableError {
    #[error("i/o error while writing output object file")]
    IOError(#[from] io::Error),

    #[error("executable entry point is not set")]
    EntryNotSet,

    #[error("executable entry symbol is not found or is undefined")]
    EntryUndefined(String),
}

impl Executable {
    pub(crate) fn write_object(
        path: PathBuf,
        layout: Layout,
        context: &LinkContext,
    ) -> Result<(), ExecutableError> {
        let mut file = BufWriter::new(File::create(path)?);
        let entry_ident = layout.entry.as_ref().ok_or(ExecutableError::EntryNotSet)?;

        let entry_symbol = context
            .symbol_table
            .get(entry_ident)
            .ok_or_else(|| ExecutableError::EntryUndefined(entry_ident.clone()))?;

        let entry_symbol = context.symbol(*entry_symbol);
        if !entry_symbol.is_defined() {
            return Err(ExecutableError::EntryUndefined(entry_ident.clone()));
        }
        log::debug!("entry symbol is at 0x{:08X}", entry_symbol.value);

        file.write_all(
            &FileHeaderBuilder::new()
                .entry(entry_symbol.value)
                .prog_headers_len(layout.segments.iter().filter(|(_, s)| s.size > 0).count())
                .build(Endianness::Little),
        )?;

        let offset_counter =
            size_of::<ElfHeader>() + size_of::<ElfProgramHeader>() * layout.segments.len();
        let mut offset_counter = offset_counter as u64;

        let mut output_sections = IndexMap::new();

        for segment in layout.segments.values() {
            if segment.size == 0 {
                continue;
            }

            let page_offset = segment.start & (ElfProgramHeader::ALIGN - 1);
            offset_counter = utils::align_up(offset_counter, ElfProgramHeader::ALIGN) | page_offset;

            log::debug!("Inserting segment name '{}' offset {}", segment.name, offset_counter);

            let ph = ProgramHeaderBuilder::new()
                .addr(segment.start)
                .flags(segment.flags)
                .offset(offset_counter)
                .mem_size(segment.size)
                .file_size(segment.size)
                .build(Endianness::Little);


            let sections = output_sections.entry(offset_counter).or_default();

            offset_counter += segment.size();
            file.write_all(&ph)?;
        }

        for (offset, sections) in output_sections {
            file.seek(SeekFrom::Start(offset))?;
            for output_section in sections {
                for input_section in &output_section.inner_sections {
                    let obj: Rc<InputObject> =
                        input_section.source().upgrade().ok_or(LoadableObjectError::NoSource)?;

                    let mut obj = obj.inner.borrow_mut();
                    let reader = obj.reader.as_mut().ok_or(LoadableObjectError::NoSource)?;

                    reader.seek(SeekFrom::Start(input_section.file_offset()))?;
                    log::debug!("about to write at position: 0x{:08X}", file.stream_position()?);
                    let mut section_content = vec![0u8; input_section.size() as usize];
                    reader.read_exact(&mut section_content[..input_section.size() as usize])?;

                    // apply relocations
                    if let Some(rel_tbl) = obj.relocations.get(&input_section.section_no) {
                        for rel in rel_tbl {
                            let sym =
                                rel.symbol.as_ref().ok_or(LoadableObjectError::SymbolUnresolved)?;

                            log::debug!(
                                "applying patch: SYM VALUE {:08X}; ADDEND: {}; OFFSET: {:08X}",
                                sym.value(),
                                rel.addend,
                                rel.offset
                            );

                            let p = (input_section.address() + rel.offset) as i64;
                            let a = rel.addend;
                            let s = sym.value() as i64;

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

                    let n = file.write(&section_content[..input_section.size() as usize])?;
                    file.flush()?;
                    if n < input_section.size() as usize {
                        return Err(LoadableObjectError::SectionSizeDiscrapency);
                    }
                    log::debug!("wrote {} bytes from section {}", n, input_section.name());
                }
            }
        }

        Ok(())
    }
}
