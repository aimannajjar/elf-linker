OUTPUT_FORMAT("elf64-x86-64", "elf64-x86-64", "elf64-x86-64")
OUTPUT_ARCH(i386:x86-64)
ENTRY (_start)
SECTIONS
{
  PROVIDE (__executable_start = SEGMENT_START("text-segment", 0x400000));
  . = SEGMENT_START("text-segment", 0x400000);
  .text           :
  {
    *(.text.unlikely)
    *(.text.exit)
    *(.text.startup)
    *(.text.hot )
    *(.text)
    *(.stub)
    *(.gnu.warning)
  }
  PROVIDE (__etext = .);
  PROVIDE (_etext = .);
  PROVIDE (etext = .);
  . = ALIGN(0x1000);
  . = SEGMENT_START("rodata-segment", .);
  .rodata         : { *(.rodata) *(.rodata.str1.1) }
  . = ALIGN(0x1000);
  . = SEGMENT_START("data-segment", .);
  .data           :
  {
    *(.data)
  }
  _edata = .;
  PROVIDE (edata = .);
  . = ALIGN(0x1000);
  . = SEGMENT_START("bss-segment", .);
  .bss            :
  {
    *(.dynbss)
    *(.bss)
    *(COMMON)
  }
  . = ALIGN(8);
  _end = .;
  PROVIDE (end = .);
}

