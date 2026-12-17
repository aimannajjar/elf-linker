//! ELF module defines low-level representation of ELF structures
//! it can be used to read in data structures from a BufReader
//! and will correctly account for endianness. However, returned
//! value must are recommended be parsed into higher-level abstraction,
//! see [crate::object::parser::ElfObjectParser](ElfObjectParser) as en example.
pub(crate) mod header;
pub(crate) mod section;
pub(crate) mod string_table;
