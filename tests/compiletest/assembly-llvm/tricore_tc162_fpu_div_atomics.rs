//@ mode: assembly-llvm
//@ targets: tricore-tc162-unknown-none-eabi
//@ compile-flags: -C opt-level=2
#![no_std]

use core::sync::atomic::{AtomicU32, Ordering};

// CHECK-NOT: __atomic_
// CHECK-LABEL: tc162_ops:
// CHECK-DAG: add.f
// CHECK-DAG: div.u
// CHECK-DAG: cmpswap.w
// CHECK-DAG: dsync
#[unsafe(no_mangle)]
pub extern "C" fn tc162_ops(a: f32, b: f32, n: u32, d: u32, slot: &AtomicU32) -> u32 {
    let f = a + b;
    let q = n / (d | 1);
    let old = match slot.compare_exchange(q, f.to_bits(), Ordering::SeqCst, Ordering::SeqCst) {
        Ok(v) | Err(v) => v,
    };
    old
}
