//@ mode: assembly-llvm
//@ targets: rh850-g4mh-unknown-none-eabi
//@ compile-flags: -C opt-level=2
#![no_std]

use core::sync::atomic::{AtomicU32, Ordering};

// CHECK-NOT: __atomic_
// CHECK-LABEL: rh850_ops:
// CHECK-DAG: addf.s
// CHECK-DAG: divq
// CHECK-DAG: ldl.w
// CHECK-DAG: stc.w
// CHECK-DAG: syncm
#[unsafe(no_mangle)]
pub extern "C" fn rh850_ops(a: f32, b: f32, n: i32, d: i32, slot: &AtomicU32) -> u32 {
    let f = a + b;
    let q = n / (d | 1);
    let old = slot.fetch_add(f.to_bits() ^ q as u32, Ordering::SeqCst);
    old
}
