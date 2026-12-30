//@ mode: run-pass
//@ targets: tricore-tc162-unknown-none-eabi
//@ compile-flags: -C opt-level=2
//@ expected-d2: 0x00001234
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
    let raw = black_box(0x3412_0000u32);
    let swapped = raw.swap_bytes();
    let masked = (swapped & 0xFFFF) | ((swapped.count_ones() - 5) << 16);
    black_box(masked)
}
