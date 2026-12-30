//@ mode: codegen-llvm
//@ targets: tricore-tc162-unknown-none-eabi,tricore-tc18-unknown-none-eabi
//@ compile-flags: -C opt-level=0 -C instrument-coverage=mcdc
#![no_std]

// CHECK: __llvm_prf_bits
// CHECK: llvm.instrprof.mcdc
#[unsafe(no_mangle)]
pub extern "C" fn brake_decision(a: bool, b: bool, c: bool) -> u32 {
    if (a && b) || c {
        1
    } else {
        0
    }
}
