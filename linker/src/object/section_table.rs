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
    sections: IndexMap<String, Vec<Rc<Section>>>,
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

// --------------- SectionTable Impl ----------------/
impl SectionTable {
    pub(crate) fn empty() -> Self {
        Self {
            sections: IndexMap::new(),
        }
    }

    pub(crate) fn insert(&mut self, section: Rc<Section>) {
        let sections = self.sections.entry(section.name()).or_default();
        sections.push(section);
    }

    // Merge sections with same name into one section
    pub(crate) fn merge(self) -> MergedSectionTable {
        let mut merged_table = MergedSectionTable::empty();
        self.sections.into_iter().for_each(|(name, sections)| {
            merged_table
                .sections
                .insert(name.clone(), MergedSection::from_sections(name, sections));
        });
        merged_table
    }
}

impl Display for SectionTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (_, group) in self.sections.iter() {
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
    pub fn from_sections(name: String, sections: Vec<Rc<Section>>) -> MergedSection {
        let total_size: usize = sections.iter().map(|m| m.size()).sum();
        MergedSection {
            // TODO: handle flags appropriately
            // TODO: might also be a good point to warn on non-zero start addresses as we ignore
            // these when we build a merged section
            section: Section::empty(&name, SectionType::Program)
                .size(total_size)
                .flags(SectionFlags::empty())
                .build(),
            inner_sections: sections,
        }
    }

    pub(crate) fn set_address_aligned(&self, start: usize, alignment: usize) -> usize {
        self.section.set_address_aligned(start, alignment)
    }

    pub(crate) fn size(&self) -> usize {
        self.section.size()
    }
}

impl Display for MergedSection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.section)
    }
}
