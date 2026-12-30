//@ mode: codegen-llvm
//@ targets: tricore-tc162-unknown-none-eabi,tricore-tc18-unknown-none-eabi
//@ compile-flags: -C opt-level=2 -C overflow-checks=yes
#![no_std]

// CHECK-LABEL: @checked_add_u32
// CHECK: icmp ult i32
// CHECK: panic_const_add_overflow
// CHECK: unreachable
// CHECK-NOT: landingpad
#[unsafe(no_mangle)]
pub extern "C" fn checked_add_u32(a: u32, b: u32) -> u32 {
    a + b
}
