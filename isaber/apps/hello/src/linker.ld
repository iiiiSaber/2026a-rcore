OUTPUT_ARCH(riscv)


BASE_ADDRESS = 0x80400000;

/* Record the address of _start as the entry point in the ELF header. */
ENTRY(_start)

SECTIONS
{
    /* The location counter (.) starts at the address kernel jumps to. */
    . = BASE_ADDRESS;

    .text : {
        /* Put the assembly entry first so kernel reaches _start. */
        *(.text._start)
        *(.text .text.*)
    }

    /* Group read-only data, initialized writable data, and zero-initialized storage. */
    .rodata : { *(.rodata .rodata.* .srodata .srodata.*) }
    .data : { *(.data .data.* .sdata .sdata.*) }
    .bss : { *(.bss .bss.* .sbss .sbss.*) }
}