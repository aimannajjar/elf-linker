pub mod library;
pub mod object;
mod utils;

use std::{path::PathBuf, rc::Rc};

use anyhow::{Context, Result};

use crate::library::Library;
use crate::object::{LinkedObjectFile, RelocatableObjectFile, Section, SectionFlags, SymbolFlags};
use crate::utils::align_up;

// TODO: make it configurable, currently used for aligning segments only
// symbols are aligned based on symbol table entries
const PAGE_SIZE: usize = 1 << 12;

/// Linker holds linking configuration and implements linking interface
/// Create empty using [Linker::new()], add input objects via [Linker::add_object()]
/// and libraries via [Linker::add_library()]. You can then call [Linker::link()]
/// to created a linked object
#[non_exhaustive]
pub struct Linker {
    object_paths: Vec<PathBuf>,
    library_paths: Vec<PathBuf>,
}

// ------------------ Linker Impl ---------------------

impl Linker {
    pub fn new() -> Self {
        Self {
            object_paths: Vec::new(),
            library_paths: Vec::new(),
        }
    }

    pub fn add_object(mut self, path: PathBuf) -> Self {
        self.object_paths.push(path);
        self
    }

    pub fn add_library(mut self, path: PathBuf) -> Self {
        self.library_paths.push(path);
        self
    }

    pub fn link(self) -> Result<LinkedObjectFile> {
        let mut output_object = LinkedObjectFile::empty();

        // --------------------
        // Read in input object files
        for object_path in self.object_paths {
            let input_object = Rc::new(
                RelocatableObjectFile::open(&object_path)
                    .context(format!(
                        "failed to open object file: {}",
                        object_path.to_string_lossy()
                    ))?
                    .parse()
                    .context(format!(
                        "failed to parse object file: {}",
                        object_path.to_string_lossy()
                    ))?,
            );

            println!("---- INPUT OBJECT {} ------", object_path.to_string_lossy());
            println!("{}", input_object);

            output_object.add_input_object(&input_object)?;
        }

        // --------------------
        // Read in libraries
        for library_path in self.library_paths {
            let library = Rc::new(
                Library::open(&library_path)
                    .context(format!(
                        "failed to open library file: {}",
                        library_path.to_string_lossy()
                    ))?
                    .parse()
                    .context(format!(
                        "failed to parse library file: {}",
                        library_path.to_string_lossy()
                    ))?,
            );

            println!(
                "-------- LIBRARY {} --------- ",
                library_path.to_string_lossy()
            );

            println!("{}", library);

            // --------------------
            // Search library for unresolved symbols and load them
            output_object.load_library(&*library)?;
        }

        // --------------------
        // Allocate storate for common symbols in .bss
        let bss_common = Rc::new(
            Section::empty(".bss")
                .flags(SectionFlags::READ | SectionFlags::WRITE | SectionFlags::ALLOC)
                .build(),
        );

        for (_, symbol) in &output_object.symbol_table {
            if symbol.flags().contains(SymbolFlags::COMMON) {
                log::debug!(
                    "relocating undefined symbol `{}` to common .bss section {:p}",
                    symbol.name(),
                    &*bss_common
                );

                // pad .bss to properly align
                let value = match symbol.alignment() {
                    0 | 1 => symbol.value(),
                    alignment => align_up(bss_common.size(), alignment),
                };

                let padding = bss_common.size() - value;
                symbol.set_value(value);
                symbol.set_section(bss_common.clone());
                bss_common.expand(padding + symbol.size());
            }
        }
        log::debug!("added {} B common .bss section", bss_common.size());
        output_object.add_section(bss_common.clone())?;

        output_object.merge_sections()?;
        output_object.allocate_storage(PAGE_SIZE)?;
        output_object.resolve_symbol_values()?;

        println!("---------- OUTPUT OBJECT ---------- ");
        println!("{}", output_object);

        Ok(output_object)
    }
}
