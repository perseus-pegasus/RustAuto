//@ mode: codegen-llvm
//@ targets: tricore-tc18-unknown-none-eabi
//@ compile-flags: -C opt-level=2 -Z stack-protector=strong
#![no_std]

// CHECK-LABEL: @protected_buf
// CHECK: sspstrong
#[unsafe(no_mangle)]
pub extern "C" fn protected_buf(seed: u32) -> u32 {
    let mut buf = [0u32; 8];
    buf[0] = seed;
    buf[7] = seed.wrapping_add(1);
    core::hint::black_box(&mut buf);
    buf[0].wrapping_add(buf[7])
}
