//@ mode: assembly-llvm
//@ targets: tricore-tc162-unknown-none-eabi,tricore-tc18-unknown-none-eabi
//@ compile-flags: -C opt-level=2
#![no_std]

// CHECK-LABEL: tc_extreg_cmpswap:
// CHECK: cmpswap.w
// CHECK: ret
#[unsafe(no_mangle)]
pub extern "C" fn tc_extreg_cmpswap(addr: *mut u32, mut val: u32, cmp: u32) -> u32 {
    unsafe {
        core::arch::asm!(
            "cmpswap.w [{addr}]0, e2",
            addr = in(reg_addr) addr,
            inout("d2") val,
            in("d3") cmp,
            options(nostack, preserves_flags),
        );
    }
    val
}
