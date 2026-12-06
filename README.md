# rCore 2026a

My progress through the LearningOS rCore course. `isaber` is my minimal bare-metal RISC-V operating system. It boots through RustSBI, runs one user program in U-mode, and handles its `exit(0)` syscall in S-mode. [rCore Tutorial Guide](https://learningos.github.io/rCore-Tutorial-Guide/)

## Chapter 1 · Kernel boot

- Cargo builds a freestanding Rust executable for `riscv64gc-unknown-none-elf` with `#![no_std]` and `#![no_main]`. [Cargo configuration](isaber/.cargo/config.toml)
- The linker puts `_start` at `0x80200000`, where the course’s RustSBI firmware hands off control. The assembly entry sets up a 16 KiB stack before jumping to `rust_main`. [Linker script](isaber/src/linker.ld) · [Assembly entry](isaber/src/entry.asm)
- The first milestone printed `Hello, world!` through SBI Console Putchar and shut down through SBI System Reset. [SBI calls](isaber/src/main.rs)

## Chapter 2 · Minimal os

- The `hello` user crate links at `0x80400000`. The kernel embeds its raw binary in read-only data, copies it to that address, and executes `fence.i` before entering it. [User linker script](isaber/apps/hello/src/linker.ld) · [Embedded app](isaber/src/Link_app.S)
- `enter_user` switches to a separate user stack and executes `sret`. The app requests `exit(0)` with `ecall`. The trap entry recovers the kernel stack, and the Rust handler prints the result and asks RustSBI to shut down. [Handoff and trap assembly](isaber/src/trap.S) · [Kernel handler](isaber/src/main.rs)

## Run in QEMU

Tested on Ubuntu 24.04 with QEMU 8.2.2. With Rustup installed, set up the tools once.

```bash
sudo apt install qemu-system-misc
rustup toolchain install nightly-2024-05-02 --profile minimal \
  --component llvm-tools-preview --target riscv64gc-unknown-none-elf
cargo +nightly-2024-05-02 install cargo-binutils --version 0.4.0 --locked
```

From the repository root, build the user app and extract its loadable bytes into `hello.bin`.

```bash
app=isaber/target/user/riscv64gc-unknown-none-elf/debug/hello

cargo +nightly-2024-05-02 rustc --manifest-path isaber/apps/hello/Cargo.toml \
  --target riscv64gc-unknown-none-elf --target-dir isaber/target/user \
  -- -C link-arg=-Tsrc/linker.ld &&
  rustup run nightly-2024-05-02 rust-objcopy -O binary "$app" "$app.bin"
```

Build the kernel and extract the course firmware from `origin/ch1`. Touching `Link_app.S` makes Cargo rebuild the kernel with the current app bytes.

```bash
cd isaber
elf=target/riscv64gc-unknown-none-elf/debug/isaber

touch src/Link_app.S &&
  cargo +nightly-2024-05-02 build &&
  rustup run nightly-2024-05-02 rust-objcopy -O binary "$elf" "$elf.bin" &&
  git show origin/ch1:bootloader/rustsbi-qemu.bin > target/rustsbi-qemu.bin &&
  qemu-system-riscv64 -machine virt -nographic \
    -bios target/rustsbi-qemu.bin \
    -device "loader,file=$elf.bin,addr=0x80200000"
echo "$?"
```

After the RustSBI boot messages, the kernel prints `Kernel boots!` and then `syscall: exit!`. QEMU exits with status `0`.
