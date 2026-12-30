#![allow(dead_code)] // keep unused constants for future functionalities

/* ELF Magic */
pub(crate) const MAGIC: [u8; 4] = *b"\x7fELF";

/* ELF Version */
pub(crate) const EV_CURRENT: u32 = 1;

/* Machine types */
pub(crate) const EM_X86_64: u16 = 62;

/* Identity Field Indexes */
pub(crate) const EI_MAG0: usize = 0;
pub(crate) const EI_MAG1: usize = 1;
pub(crate) const EI_MAG2: usize = 2;
pub(crate) const EI_MAG3: usize = 3;
pub(crate) const EI_CLASS: usize = 4;
pub(crate) const EI_DATA: usize = 5;
pub(crate) const EI_VERSION: usize = 6;
pub(crate) const EI_OSABI: usize = 7;
pub(crate) const EI_ABIVERSION: usize = 8;
pub(crate) const EI_PAD: usize = 9;
pub(crate) const EI_NIDENT: usize = 16;

/* ELF Types */
pub(crate) const ET_NONE: u16 = 0;
pub(crate) const ET_REL: u16 = 1;
pub(crate) const ET_EXEC: u16 = 2;
pub(crate) const ET_DYN: u16 = 3;

/* ELF File Classes */
pub(crate) const ELFCLASS32: u8 = 1;
pub(crate) const ELFCLASS64: u8 = 2;

/* Data encodings */
pub(crate) const ELFDATA2LSB: u8 = 1;
pub(crate) const ELFDATA2MSB: u8 = 2;

/* OS/ABIs */
pub(crate) const ELFOSABI_SYSV: u8 = 0;

/* Section Header Types */
pub(crate) const SHT_NULL: u32 = 0;
pub(crate) const SHT_PROGBITS: u32 = 1;
pub(crate) const SHT_SYMTAB: u32 = 2;
pub(crate) const SHT_STRTAB: u32 = 3;
pub(crate) const SHT_RELA: u32 = 4;
pub(crate) const SHT_HASH: u32 = 5;
pub(crate) const SHT_DYNAMIC: u32 = 6;
pub(crate) const SHT_NOTE: u32 = 7;
pub(crate) const SHT_NOBITS: u32 = 8;
pub(crate) const SHT_REL: u32 = 9;
pub(crate) const SHT_SHLIB: u32 = 10;
pub(crate) const SHT_DYNSYM: u32 = 11;
pub(crate) const SHT_LOOS: u32 = 0x60000000;
pub(crate) const SHT_HIOS: u32 = 0x6FFFFFFF;
pub(crate) const SHT_LOPROC: u32 = 0x70000000;
pub(crate) const SHT_HIPROC: u32 = 0x7FFFFFFF;

/* Special Section Indices  */
pub(crate) const SHN_UNDEF: u16 = 0; /* Used to mark an undefined or meaningless section reference */
pub(crate) const SHN_ABS: u16 = 0xFFF1; /* Indicates that the corresponding reference is an absolute value */
pub(crate) const SHN_COMMON: u16 = 0xFFF2; /* Indicates a symbol that has been declared as a common block (Fortran COMMON or C tentative declaration) */

/* Section Header Flags */
pub(crate) const SHF_WRITE: u64 = 0x1; /* Section contains writable data */
pub(crate) const SHF_ALLOC: u64 = 0x2; /* Section is allocated in memory image of program */
pub(crate) const SHF_EXECINSTR: u64 = 0x4; /* Section contains executable instructions */

/* Binding Attribures */
pub(crate) const STB_LOCAL: u8 = 0; /* Not visible outside the object file */
pub(crate) const STB_GLOBAL: u8 = 1; /* Global symbol, visible to all object files */
pub(crate) const STB_WEAK: u8 = 2; /* Global scope, but with lower precedence than global symbols */
pub(crate) const STB_LOOS: u8 = 10; /* Environment-specific use */
pub(crate) const STB_HIOS: u8 = 12;
pub(crate) const STB_LOPROC: u8 = 13; /* Processor-specific use */
pub(crate) const STB_HIPROC: u8 = 15;

/* Symbol Types */
pub(crate) const STT_NOTYPE: u8 = 0; /* No type specified (e.g., an absolute symbol) */
pub(crate) const STT_OBJECT: u8 = 1; /* Data object */
pub(crate) const STT_FUNC: u8 = 2; /* Function entry point */
pub(crate) const STT_SECTION: u8 = 3; /* Symbol is associated with a section */
pub(crate) const STT_FILE: u8 = 4; /* Source file associated with the object file */
pub(crate) const STT_LOOS: u8 = 10; /* Environment-specific use */
pub(crate) const STT_HIOS: u8 = 12;
pub(crate) const STT_LOPROC: u8 = 13; /* Processor-specific use */
pub(crate) const STT_HIPROC: u8 = 15;
