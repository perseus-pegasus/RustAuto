#![no_std]
#![no_main]

use core::hint::black_box;
use core::panic::PanicInfo;

// FLS-15.14: Active panic=abort trap verification for checked arithmetic
// overflow and slice out-of-bounds checks.

#[cfg(panic_case = "overflow")]
const SENTINEL: u32 = 0xDEAD_AB01;

#[cfg(panic_case = "bounds")]
const SENTINEL: u32 = 0xDEAD_AB02;

#[cfg(not(any(panic_case = "overflow", panic_case = "bounds")))]
const SENTINEL: u32 = 0xDEAD_AB00;

core::arch::global_asm!(
    ".globl _panic_halt_trampoline",
    "_panic_halt_trampoline:",
    "mov d2, d4",
    ".globl _panic_halt",
    "_panic_halt:",
    "j _panic_halt",
);

unsafe extern "C" {
    fn _panic_halt_trampoline(code: u32) -> !;
}

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    unsafe {
        _panic_halt_trampoline(SENTINEL);
    }
}

#[cfg(panic_case = "overflow")]
#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> u32 {
    let a = black_box(u32::MAX);
    let b = black_box(1u32);
    black_box(a + b)
}

#[cfg(panic_case = "bounds")]
#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> u32 {
    let arr = [10u32, 20, 30, 40];
    let idx = black_box(7usize);
    black_box(black_box(arr)[idx])
}

#[cfg(not(any(panic_case = "overflow", panic_case = "bounds")))]
#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> u32 {
    panic!("default");
}
