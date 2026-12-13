pub mod object;

use crate::object::{LinkedObjectFile, RelocatableObjectFile, Section, SectionFlags, SymbolFlags};
use anyhow::{Context, Result};
use std::rc::Rc;

const PAGE_SIZE: usize = 1 << 12;

pub struct Linker;

pub(crate) fn align_up(addr: usize, alignment: usize) -> usize {
    (addr + (alignment - 1)) & !(alignment - 1)
}

// TODO: remove allow(dead_code) across project and check for dead code

impl Linker {
    pub fn link(filename: &str) -> Result<()> {
        let input_object = Rc::new(
            RelocatableObjectFile::open(filename)
                .context("failed to open object file: example")?
                .parse()
                .context("failed to parse object file")?,
        );

        println!("{}", input_object);

        let mut output_object = LinkedObjectFile::empty();

        output_object.add_input_object(&input_object)?;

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

        println!("{}", output_object);

        Ok(())
    }
}
