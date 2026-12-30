//@ mode: assembly-llvm
//@ targets: rh850-g4mh-unknown-none-ccrh
//@ compile-flags: -C opt-level=2
#![no_std]

// CHECK-LABEL: _ccrh_exported_fn:
// CHECK: jmp
#[unsafe(no_mangle)]
pub extern "C" fn ccrh_exported_fn(x: u32) -> u32 {
    x.wrapping_mul(3).wrapping_add(1)
}
