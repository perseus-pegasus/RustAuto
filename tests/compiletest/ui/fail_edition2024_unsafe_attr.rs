//@ mode: check-fail
//@ targets: tricore-tc18-unknown-none-eabi,rh850-g4mh-unknown-none-eabi
#![no_std]

#[no_mangle] //~ ERROR unsafe attribute used without unsafe
pub extern "C" fn bad() -> u32 {
    0
}
