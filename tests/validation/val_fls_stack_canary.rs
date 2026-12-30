#![no_std]
#![no_main]

use core::hint::black_box;
use core::panic::PanicInfo;
use core::ptr::{read_volatile, write_volatile};

// FLS-21.03: Stack-protector (__stack_chk_guard / __stack_chk_fail) trip
// verification under -Z stack-protector=strong on TriCore.

const CANARY_VAL: usize = 0x000A_0DFF;
const TRIP_MARKER: u32 = 0xCAFE_5599;

#[unsafe(no_mangle)]
pub static __stack_chk_guard: usize = CANARY_VAL;

core::arch::global_asm!(
    ".globl _canary_tripped_trampoline",
    "_canary_tripped_trampoline:",
    "mov d2, d4",
    ".globl _canary_tripped",
    "_canary_tripped:",
    "j _canary_tripped",
);

unsafe extern "C" {
    fn _canary_tripped_trampoline(code: u32) -> !;
}

#[unsafe(no_mangle)]
pub extern "C" fn __stack_chk_fail() -> ! {
    unsafe {
        _canary_tripped_trampoline(TRIP_MARKER);
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    loop {}
}

#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn corrupt_guard(seed: u32) -> u32 {
    let mut buf = [0u32; 8];
    buf[0] = black_box(seed);
    let base = buf.as_mut_ptr();
    let mut found = false;
    unsafe {
        for off in 8isize..24isize {
            let slot = base.offset(off);
            if read_volatile(slot) == CANARY_VAL as u32 {
                write_volatile(slot, 0xBAD0_C0DE);
                found = true;
                break;
            }
        }
        if !found {
            for off in (-8isize..0isize).rev() {
                let slot = base.offset(off);
                if read_volatile(slot) == CANARY_VAL as u32 {
                    write_volatile(slot, 0xBAD0_C0DE);
                    found = true;
                    break;
                }
            }
        }
    }
    black_box(buf[0]).wrapping_add(found as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> u32 {
    black_box(corrupt_guard(black_box(0x42)))
}
