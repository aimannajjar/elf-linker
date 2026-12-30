//! ELF module defines low-level representations of various ELF structures
//! it can be used to read in data structures from a BufReader
//! and will correctly account for endianness. However, it is highly
//! recommended to validate and parse returned data into a higher-level abstraction,
//! see [crate::parsed::parser::ElfObjectParser] as an example of that.
pub(crate) mod abi;
pub(crate) mod header;
pub(crate) mod relocation;
pub(crate) mod section;
pub(crate) mod segment;
pub(crate) mod string_table;
pub(crate) mod symbol;
