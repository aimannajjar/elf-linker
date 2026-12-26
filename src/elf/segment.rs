#[repr(C, packed)]
pub(crate) struct ElfProgramHeader {
    pub(crate) p_type: [u8; 4],   /* Type of segment */
    pub(crate) p_flags: [u8; 4],  /* Segment attributes */
    pub(crate) p_offset: [u8; 8], /* Offset in file */
    pub(crate) p_vaddr: [u8; 8],  /* Virtual address in memory */
    pub(crate) p_paddr: [u8; 8],  /* Reserved */
    pub(crate) p_filesz: [u8; 8], /* Size of segment in file */
    pub(crate) p_memsz: [u8; 8],  /* Size of segment in memory */
    pub(crate) p_align: [u8; 8],  /* Alignment of segment */
}

impl ElfProgramHeader {
    pub(crate) const PT_LOAD: u32 = 0x1;
    pub(crate) const ALIGN: u64 = 0x1000;
}
