//@ mode: check-fail
//@ targets: tricore-tc18-unknown-none-eabi,rh850-g4mh-unknown-none-eabi
#![no_std]

pub fn bad(p: *const u32) -> u32 {
    *p //~ ERROR dereference of raw pointer is unsafe
}
