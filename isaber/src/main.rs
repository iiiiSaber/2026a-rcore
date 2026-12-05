#![no_std]
#![no_main]

use core::arch::{asm, global_asm};

mod lang_items;

global_asm!(include_str!("entry.asm"));

const SBI_CONSOLE_PUTCHAR: usize = 0x01;
const SBI_SYSTEM_RESET: usize = 0x53525354;

// Preserve the symbol name used by entry.asm.
#[no_mangle]
extern "C" fn rust_main() -> ! {
    for &byte in b"Hello, world!\n" {
        console_putchar(byte);
    }
    shutdown();
}

fn console_putchar(byte: u8) {
    // The legacy console call takes the byte and returns its status in a0.
    unsafe {
        asm!(
            "ecall",
            in("a7") SBI_CONSOLE_PUTCHAR,
            inlateout("a0") usize::from(byte) => _,
        );
    }
}

fn shutdown() -> ! {
    // System Reset function 0, shutdown type 0, and no failure reason.
    unsafe {
        asm!(
            "ecall",
            in("a7") SBI_SYSTEM_RESET,
            in("a6") 0usize,
            inlateout("a0") 0usize => _,
            inlateout("a1") 0usize => _,
        );
    }

    // Firmware returns only if it could not shut down.
    loop {
        core::hint::spin_loop();
    }
}
