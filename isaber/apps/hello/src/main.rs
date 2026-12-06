#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;

const SYS_EXIT: usize = 93;

#[no_mangle]
extern "C" fn _start() -> ! {
    // In user mode, ecall passes syscall 93 and exit status 0 to the kernel.
    unsafe {
        asm!(
            "ecall",
            in("a7") SYS_EXIT,
            inlateout("a0") 0usize => _,
        );
    }

    // Stay here if the syscall returns unexpectedly.
    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
