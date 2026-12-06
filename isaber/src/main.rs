#![no_std]
#![no_main]

use core::{arch::{asm, global_asm}, ptr::{addr_of, copy_nonoverlapping}};

mod lang_items;

global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("Link_app.S"));
global_asm!(include_str!("trap.S"));

const SBI_CONSOLE_PUTCHAR: usize = 0x01;
const SBI_SYSTEM_RESET: usize = 0x53525354;

// use entry point address
const APP_BASE_ADDRESS:usize = 0x8040_0000;

// Rust external declaration block
// It tells Rust about symbols whose definitions come from somewhere else.
// The linker resolves their names when it builds the final program.
// The linker will see that it comes from our assembly.
extern "C" {
    static app_start:u8;
    static app_end: u8;
    static user_stack_top: u8;
}


// the args will be placed at a0, a1, a2 ...
extern "C" {
    fn enter_user(entry: usize, user_sp: usize) -> !;
    fn trap_entry();
}


// load the user binary into APP_BASE_ADDRESS
fn load_app() {
    unsafe {
        // get the address of user binary code in memory according the global label.
        let start = addr_of!(app_start);
        let end = addr_of!(app_end);
        let len = end.offset_from(start);
        // copy these user binary code into APP_BASE_ADDRESS.
        assert!(len >= 0_isize);
        copy_nonoverlapping(start, APP_BASE_ADDRESS as *mut u8, len as usize);

        // makes previous memory writes visible to later instruction
        // fetches on the same RISC-V hart.
        // Since cpu will cache the instructions, we need to use this to tell
        // cpu fetch newest one. Like flush into disk in file system.
        asm!(
            "fence.i"
        )
    }
}

// `#[no_mangle]` Preserve the symbol name used by entry.asm.
#[no_mangle]
extern "C" fn rust_main() -> ! {

    print("Kernel boots!\n\n");

    load_app();

    // move the trap_entry into stvec
    unsafe {
        asm!(
            "csrw stvec, {entry}",
            entry = in(reg) trap_entry as usize,
        );
    }

    // then call enter_user to hand off to user application.
    unsafe {
        let ustk = addr_of!(user_stack_top);
        enter_user(APP_BASE_ADDRESS as usize, ustk as usize);
    }
}

#[no_mangle]
extern "C" fn user_trap(cause: usize, syscall: usize, status: usize) -> ! {
    if  (cause, syscall, status) == (8, 93, 0) {
        print("syscall: exit!\n");
        shutdown();
    } else {
        print("other syscall");
        panic!()
    }
}

fn print(s: &str) -> () {
    for byte in s.bytes() {
        console_putchar(byte)
    };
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
