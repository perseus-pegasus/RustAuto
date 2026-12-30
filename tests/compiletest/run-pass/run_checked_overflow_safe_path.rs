//@ mode: run-pass
//@ targets: tricore-tc162-unknown-none-eabi
//@ compile-flags: -C opt-level=2 -C overflow-checks=yes
//@ expected-d2: 100
#![no_std]
#![no_main]

use core::hint::black_box;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> u32 {
    let a = black_box(40u32);
    let b = black_box(55u32);
    let safe_sum = a + b;
    let clamped = match black_box(u32::MAX).checked_add(1) {
        Some(v) => v,
        None => 5,
    };
    black_box(safe_sum + clamped)
}
