mod archive;
mod elf;
pub mod library;
pub mod object;
pub(crate) mod script;
mod utils;
mod context;

use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::library::Library;
use crate::object::LoadableObject;
use crate::object::RelocatableObject;
use crate::utils::Endianness;

/// Linker holds linking configuration and implements linking interface
/// Create empty using [Linker::new()], add input objects via [Linker::add_object()]
/// and libraries via [Linker::add_library()]. You can then call [Linker::link()]
/// to created a linked object
#[non_exhaustive]
pub struct Linker {
    object_paths: Vec<PathBuf>,
    library_paths: Vec<PathBuf>,
    script_source: String,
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

    pub fn link(self) -> Result<LoadableObject> {
        let mut output_object = LoadableObject::empty(Endianness::Little);

        // Parse linker script
        let script = Some(script::parser::parse_source(self.script_source)?);

        // --------------------
        // Read in input object files
        for object_path in self.object_paths {
            let input_object = RelocatableObject::from_path(&object_path)
                .context(format!(
                    "failed to open object file: {}",
                    object_path.to_string_lossy()
                ))
                .context(format!(
                    "failed to parse object file: {}",
                    object_path.to_string_lossy()
                ))?;

            println!(
                "\n\t\t---- ADDING INPUT OBJECT {} ------\n",
                object_path.to_string_lossy()
            );
            println!("{}", input_object);

            output_object.add_input_object(input_object)?;
        }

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

        // Execute script
        output_object.build(script.unwrap())?;

        // Resolve symbol values
        output_object.resolve_symbol_values()?;

        // TODO: resolve symbol values
        // Then fix ups!

        println!("\n\t\t---------- WRITING OUTPUT OBJECT ---------- \n");
        println!("{}", output_object);

        output_object.write_object("./a.out".into())?;

        Ok(output_object)
    }
}
