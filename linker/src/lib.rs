pub mod object;
use std::rc::Rc;

use crate::object::{LinkedObjectFile, RelocatableObjectFile};
use anyhow::{Context, Result};

pub struct Linker;

const PAGE_SIZE: usize = 1 << 12;

impl Linker {
    pub fn link(filename: &str) -> Result<()> {
        let input_object = Rc::new(
            RelocatableObjectFile::open(filename)
                .context("failed to open object file: example")?
                .parse()
                .context("failed to parse object file")?,
        );

        let mut output_object = LinkedObjectFile::empty();

        output_object.add_input_object(&input_object)?;

        // let mut sections_table: HashMap<String, Section> = HashMap::new();
        // for input_section in &input_object.sections {
        //     let output_section = sections_table
        //         .entry(input_section.name())
        //         .or_insert(Section::empty(&input_section.name()).build());
        //
        //     output_section.add_input_section(input_object.clone(), input_section.clone());
        // }
        //
        // for (_, section) in sections_table {
        //     output_object.add_section(section);
        // }

        output_object.merge_sections()?;
        output_object.allocate_storage(PAGE_SIZE)?;

        println!("{}", output_object);

        Ok(())
    }
}
