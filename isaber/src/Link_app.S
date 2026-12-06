    .section .rodata.apps, "a" #  "a" means read only
    .global app_start
    .global app_end


app_start:
    # inserts our user file’s bytes at the current position.
    .incbin "target/user/riscv64gc-unknown-none-elf/debug/hello.bin"
app_end:
