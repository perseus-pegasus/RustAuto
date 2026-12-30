//@ mode: check-fail
//@ targets: tricore-tc18-unknown-none-eabi,rh850-g4mh-unknown-none-eabi
#![no_std]

pub fn bad(x: u32) -> u32 {
    x == 1 //~ ERROR mismatched types
}
