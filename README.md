# rCore 2026a

My progress through the LearningOS rCore course. The first exercise, `isaber`, is a small bare-metal RISC-V kernel that prints `Hello, world!` and shuts down. [rCore Tutorial Guide](https://learningos.github.io/rCore-Tutorial-Guide/)

## Chapter 1 · `isaber`

- Cargo builds a freestanding Rust executable for `riscv64gc-unknown-none-elf` with `#![no_std]` and `#![no_main]`. [Cargo configuration](isaber/.cargo/config.toml)
- The linker puts `_start` at `0x80200000`, where the course’s RustSBI firmware hands off control. The assembly entry sets up a 16 KiB stack before jumping to `rust_main`. [Linker script](isaber/src/linker.ld) · [Assembly entry](isaber/src/entry.asm)
- `rust_main` prints the greeting one byte at a time through SBI Console Putchar, then calls SBI System Reset to shut down. [Rust entry and SBI calls](isaber/src/main.rs)

### Run in QEMU

Tested on Ubuntu 24.04 with QEMU 8.2.2. With Rustup installed, set up the tools once.

```bash
sudo apt install qemu-system-misc
rustup toolchain install nightly-2024-05-02 --profile minimal \
  --component llvm-tools-preview --target riscv64gc-unknown-none-elf
cargo +nightly-2024-05-02 install cargo-binutils --version 0.4.0 --locked
```

From the repository root, build the kernel and extract the course firmware from `origin/ch1` into Cargo’s build directory.

```bash
cd isaber
elf=target/riscv64gc-unknown-none-elf/debug/isaber

cargo +nightly-2024-05-02 build &&
  rustup run nightly-2024-05-02 rust-objcopy -O binary "$elf" "$elf.bin" &&
  git show origin/ch1:bootloader/rustsbi-qemu.bin > target/rustsbi-qemu.bin &&
  qemu-system-riscv64 -machine virt -nographic \
    -bios target/rustsbi-qemu.bin \
    -device "loader,file=$elf.bin,addr=0x80200000"
echo "$?"
```

After the RustSBI boot messages, the kernel prints `Hello, world!`. QEMU then exits with status `0`.

## Chapter progress

| Chapter | Topic | Status |
| --- | --- | --- |
| `ch1` | Boot and a bare-metal Hello World | Complete in `isaber` |
| `ch2` | Batch processing | TODO |
| `ch3` | Multiprogramming and time-sharing | TODO |
| `ch4` | Address spaces | TODO |
| `ch5` | Process management | TODO |
| `ch6` | File systems and I/O | TODO |
| `ch7` | Interprocess communication | TODO |
| `ch8` | Concurrency and synchronization | TODO |

The chapter branches contain the course starter code. The original course instructions cover lab setup, grading, and submission. [Course README on `ch1`](https://github.com/iiiiSaber/2026a-rcore/blob/ch1/README.md)
