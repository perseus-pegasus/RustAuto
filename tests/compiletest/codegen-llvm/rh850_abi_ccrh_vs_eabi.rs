//@ mode: codegen-llvm
//@ targets: rh850-g4mh-unknown-none-eabi,rh850-g4mh-unknown-none-ccrh
//@ compile-flags: -C opt-level=2
#![no_std]

// CHECK-LABEL: define dso_local noundef i64 @rh850_abi_add
// CHECK: attributes #0 = { {{.*}}nounwind
#[unsafe(no_mangle)]
pub extern "C" fn rh850_abi_add(a: u32, b: u64) -> u64 {
    (a as u64).wrapping_add(b)
}
