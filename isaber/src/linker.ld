OUTPUT_ARCH(riscv)

/* Record the address of _start as the entry point in the ELF header. */
ENTRY(_start)

SECTIONS
{
    /* The location counter (.) starts at the address RustSBI jumps to. */
    . = 0x80200000;

    .text : {
        /* Put the assembly entry first so RustSBI reaches _start. */
        *(.text.entry)
        *(.text .text.*)
    }

    /* Group read-only data, initialized writable data, and zero-initialized storage. */
    .rodata : {KEEP(*(.rodata.apps)) *(.rodata .rodata.* .srodata .srodata.*) }
    .data : { *(.data .data.* .sdata .sdata.*) }
    .bss : { *(.bss .bss.* .sbss .sbss.*) }
}
