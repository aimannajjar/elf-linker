pub mod object;

use std::{collections::HashMap, rc::Rc};

use crate::object::{ObjectFile, Section};
use anyhow::{Context, Result};

pub struct Linker;

const PAGE_SIZE: usize = 1 << 12;

impl Linker {
    pub fn link(filename: &str) -> Result<()> {
        let input_object = Rc::new(
            ObjectFile::open(filename)
                .context("failed to open object file: example")?
                .parse()
                .context("failed to parse object file")?,
        );

        let mut output_object = ObjectFile::empty();

        let mut sections_table: HashMap<String, Section> = HashMap::new();
        for input_section in &input_object.sections {
            let output_section = sections_table
                .entry(input_section.name())
                .or_insert(Section::empty(&input_section.name()).build());

            output_section.add_input_section(input_object.clone(), input_section.clone());
        }

        for (_, section) in sections_table {
            output_object.add_section(section);
        }

        output_object.allocate_storage(PAGE_SIZE);

        println!("LINKED OBJECT:\n{}", output_object);

        Ok(())
    }
}
