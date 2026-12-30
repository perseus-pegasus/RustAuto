//@ mode: assembly-llvm
//@ targets: tricore-tc18-unknown-none-eabi
//@ compile-flags: -C opt-level=2
#![no_std]

// CHECK-NOT: __adddf3
// CHECK-NOT: __muldf3
// CHECK-LABEL: tc18_dfpu:
// CHECK-DAG: add.df
// CHECK-DAG: mul.df
#[unsafe(no_mangle)]
pub extern "C" fn tc18_dfpu(a: f64, b: f64, c: f64) -> f64 {
    (a + b) * c
}
