    .section .text.entry, "ax"
    .globl _start
    .type _start, @function
_start:
    # - la sp, boot_stack_top loads the address of boot_stack_top
    la sp, boot_stack_top
    # - tail rust_main jumps to rust_main without creating a new return address.
    tail rust_main
    .size _start, . - _start

    .section .bss.stack, "aw", @nobits
    .balign 16
    .space 16 * 1024
boot_stack_top:
