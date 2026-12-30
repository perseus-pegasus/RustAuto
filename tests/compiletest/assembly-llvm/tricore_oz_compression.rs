//@ mode: assembly-llvm
//@ targets: tricore-tc18-unknown-none-eabi
//@ compile-flags: -C opt-level=z
#![no_std]

// CHECK-LABEL: oz_compute:
// CHECK: ret
#[unsafe(no_mangle)]
pub extern "C" fn oz_compute(a: u32, b: u32) -> u32 {
    let mut acc = a;
    for i in 0..8u32 {
        acc = acc.wrapping_add(b ^ i);
    }
    acc
}
