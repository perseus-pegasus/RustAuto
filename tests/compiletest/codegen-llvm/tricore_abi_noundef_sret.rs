//@ mode: codegen-llvm
//@ targets: tricore-tc162-unknown-none-eabi,tricore-tc18-unknown-none-eabi
//@ compile-flags: -C opt-level=2
#![no_std]

#[repr(C)]
pub struct BigResult {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

// CHECK-LABEL: define dso_local void @make_big
// CHECK-SAME: sret([16 x i8])
// CHECK: attributes #0 = { {{.*}}nounwind
#[unsafe(no_mangle)]
pub extern "C" fn make_big(x: u32) -> BigResult {
    BigResult {
        a: x,
        b: x.wrapping_add(1),
        c: x.wrapping_add(2),
        d: x.wrapping_add(3),
    }
}
