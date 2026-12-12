pub mod object;

use crate::object::{LinkedObjectFile, RelocatableObjectFile, Section, SectionFlags, SymbolFlags};
use anyhow::{Context, Result};
use std::rc::Rc;

const PAGE_SIZE: usize = 1 << 12;

pub struct Linker;

// FIXME:
//  wrong section_no in symbol value is not panicking
//  updated section start is not reflected in Rc<Section> stored in the Symbol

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

        // Allocate storate for common symbols in .bss
        let bss_common = Section::empty(".bss")
            .flags(SectionFlags::READ | SectionFlags::WRITE | SectionFlags::ALLOC)
            .build();

        for (_, symbol) in &output_object.symbol_table {
            if symbol.flags().contains(SymbolFlags::UNDEFINED) {
                bss_common.expand(symbol.size());
                // TODO set section of that symbol to this bss
            }
        }
        output_object.add_section(bss_common)?;

        output_object.merge_sections()?;
        output_object.allocate_storage(PAGE_SIZE)?;
        output_object.resolve_symbol_values()?;

        println!("{}", output_object);

        Ok(())
    }
}
