//@ mode: check-fail
//@ targets: tricore-tc18-unknown-none-eabi,rh850-g4mh-unknown-none-eabi
#![no_std]

pub const BAD: u8 = 250u8 + 10u8; //~ ERROR attempt to compute
