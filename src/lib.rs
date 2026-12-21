mod elf;
pub mod library;
pub mod object;
pub(crate) mod script;
mod utils;

use std::fs::File;
use std::io::{self, Read};
use std::{path::PathBuf, rc::Rc};

use anyhow::{Context, Result};

use crate::library::Library;
use crate::object::{
    LoadableObject, RelocatableObject, Section, SectionFlags, SectionType, SymbolDefFlags,
};
use crate::script::Script;
use crate::utils::align_up;

// TODO: make it configurable, currently used for aligning segments only
// symbols are aligned based on symbol table entries
const PAGE_SIZE: u64 = 1 << 12;

/// Linker holds linking configuration and implements linking interface
/// Create empty using [Linker::new()], add input objects via [Linker::add_object()]
/// and libraries via [Linker::add_library()]. You can then call [Linker::link()]
/// to created a linked object
#[non_exhaustive]
pub struct Linker {
    object_paths: Vec<PathBuf>,
    library_paths: Vec<PathBuf>,
    script_source: String,
    script: Option<Script>,
}

// ------------------ Linker Impl ---------------------

#[derive(Debug, thiserror::Error)]
pub enum LinkerError {
    #[error("i/o error while reading script")]
    ScriptIOError(#[from] io::Error),
}

impl Linker {
    pub fn new(script: PathBuf) -> Result<Self, LinkerError> {
        let mut file = File::open(script)?;
        let mut script = String::new();
        file.read_to_string(&mut script)?;

        Ok(Self {
            object_paths: Vec::new(),
            library_paths: Vec::new(),
            script_source: script,
            script: None,
        })
    }

    pub fn add_object(mut self, path: PathBuf) -> Self {
        self.object_paths.push(path);
        self
    }

    pub fn add_library(mut self, path: PathBuf) -> Self {
        self.library_paths.push(path);
        self
    }

    fn parse_script(&mut self) -> Script {
        todo!()
    }

    pub fn link(self) -> Result<LoadableObject> {
        let mut output_object = LoadableObject::empty();

        // Parse linker script
        let script = script::parser::Parser::from_source(self.script_source).parse()?;
        println!("Script: {:?}", script);

        // --------------------
        // Read in input object files
        for object_path in self.object_paths {
            let input_object = Rc::new(
                RelocatableObject::from_path(&object_path)
                    .context(format!(
                        "failed to open object file: {}",
                        object_path.to_string_lossy()
                    ))
                    .context(format!(
                        "failed to parse object file: {}",
                        object_path.to_string_lossy()
                    ))?,
            );

            println!("---- INPUT OBJECT {} ------", object_path.to_string_lossy());
            println!("{}", input_object);

            output_object.add_input_object(&input_object)?;
        }

        // todo!();

        // --------------------
        // Read in libraries
        for library_path in self.library_paths {
            let mut library = Library::open(&library_path)
                .context(format!(
                    "failed to open library file: {}",
                    library_path.to_string_lossy()
                ))?
                .parse()
                .context(format!(
                    "failed to parse library file: {}",
                    library_path.to_string_lossy()
                ))?;

            println!(
                "-------- LIBRARY {} --------- ",
                library_path.to_string_lossy()
            );

            println!("{}", library);

            // --------------------
            // Search library for unresolved symbols and load them
            output_object.use_library(&mut library)?;
        }

        // --------------------
        // Allocate storate for common symbols in .bss
        let bss_common = Rc::new(
            Section::empty(".bss", SectionType::Uninitialized)
                .flags(SectionFlags::READ | SectionFlags::WRITE | SectionFlags::ALLOC)
                .build(),
        );

        for (_, symbol) in &output_object.symbol_table {
            if symbol.flags().contains(SymbolDefFlags::COMMON) {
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
