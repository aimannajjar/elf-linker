use indexmap::IndexMap;
use std::fmt::Display;
use std::rc::Rc;

use crate::object::SectionType;

use super::Section;
use super::SectionFlags;

/// Section Table maps section name to a list of sections with that name
/// It can be converted into [MergedSectionTable] by calling [SectionTable::merge]
#[derive(Debug)]
pub(crate) struct SectionTable {
    section_map: IndexMap<String, Vec<Rc<Section>>>,
}

/// MergedSectionTable is flattened version of [SectionTable]
/// it maps section name to a single MergedSection as opposed to a list of Sections
/// SectionTable can be converted to MergedSectionTable by calling [SectionTable::merge]
#[derive(Debug)]
pub(crate) struct MergedSectionTable {
    pub(crate) sections: IndexMap<String, MergedSection>,
}

/// This represents a collection of sections that have been combined into one large sections
/// It has its own distinct Section metadata but also has references to sections it was composed of
#[derive(Debug)]
pub(crate) struct MergedSection {
    // TODO: consider having metadata dervied via methods instead, except for addresses
    section: Section,
    pub(crate) inner_sections: Vec<Rc<Section>>,
}

// --------------- SectionTable Errors --------------/
#[derive(Debug, thiserror::Error)]
pub enum MergeError {
    #[error("error merging '{}': found two different types: '{:?}' and '{:?}'", .0, .1, .2)]
    SectionTypeMismatch(String, SectionType, SectionType),
}

// --------------- SectionTable Impl ----------------/
impl SectionTable {
    pub(crate) fn empty() -> Self {
        Self {
            section_map: IndexMap::new(),
        }
    }

    pub(crate) fn insert(&mut self, section: Rc<Section>) {
        let sections = self.section_map.entry(section.name()).or_default();
        sections.push(section);
    }

    // Merge sections with same name into one section
    // This will consume the section table and return a MergedSectionTable instance
    pub(crate) fn merge(self) -> Result<MergedSectionTable, MergeError> {
        let mut merged_table = MergedSectionTable::empty();
        for (name, sections) in self.section_map {
            merged_table
                .sections
                .insert(name.clone(), MergedSection::from_sections(name, sections)?);
        }
        Ok(merged_table)
    }
}

impl Display for SectionTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (_, group) in self.section_map.iter() {
            for section in group.iter() {
                write!(f, "{}\n", *section)?;
            }
        }
        write!(f, "\n")
    }
}

// ------------------ MergedSectionTable Impl -----------------/
impl MergedSectionTable {
    fn empty() -> Self {
        MergedSectionTable {
            sections: IndexMap::new(),
        }
    }
}

impl std::fmt::Display for MergedSectionTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (_, section) in self.sections.iter() {
            write!(f, "{}\n", *section)?;
        }
        write!(f, "\n")
    }
}

// ---------------- MergedSection Impl ------------------
impl MergedSection {
    pub fn from_sections(
        name: String,
        sections: Vec<Rc<Section>>,
    ) -> Result<MergedSection, MergeError> {
        let mut section_type = None;
        let mut total_size = 0;
        let mut flags = SectionFlags::empty();
        for section in &sections {
            total_size += section.size();
            flags |= section.flags();
            if let Some(prev_type) = section_type
                && prev_type != section.section_type()
            {
                return Err(MergeError::SectionTypeMismatch(
                    section.name(),
                    prev_type,
                    section.section_type(),
                ));
            } else {
                section_type = Some(section.section_type());
            }
        }

        Ok(MergedSection {
            section: Section::empty(&name, SectionType::Program)
                .size(total_size)
                .flags(SectionFlags::empty())
                .section_type(section_type.unwrap_or(SectionType::Uninitialized))
                .build(),
            inner_sections: sections,
        })
    }

    pub(crate) fn set_address_aligned(&self, start: u64, alignment: u64) -> u64 {
        self.section.set_address_aligned(start, alignment)
    }

    pub(crate) fn size(&self) -> u64 {
        self.section.size()
    }
}

impl Display for MergedSection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.section)
    }
}
