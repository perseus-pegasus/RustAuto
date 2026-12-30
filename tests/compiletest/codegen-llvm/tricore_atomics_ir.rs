//@ mode: codegen-llvm
//@ targets: tricore-tc162-unknown-none-eabi,tricore-tc18-unknown-none-eabi
//@ compile-flags: -C opt-level=2
#![no_std]

use core::sync::atomic::{AtomicU32, Ordering};

// CHECK-LABEL: @atomic_ops_ir
// CHECK: atomicrmw add
// CHECK: cmpxchg
#[unsafe(no_mangle)]
pub extern "C" fn atomic_ops_ir(slot: &AtomicU32, delta: u32) -> u32 {
    let prev = slot.fetch_add(delta, Ordering::AcqRel);
    match slot.compare_exchange(prev, 0, Ordering::SeqCst, Ordering::Acquire) {
        Ok(v) | Err(v) => v,
    }
}
