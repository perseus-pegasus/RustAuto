//@ mode: check-fail
//@ targets: tricore-tc18-unknown-none-eabi,rh850-g4mh-unknown-none-eabi
#![no_std]

pub fn bad(x: &mut u32) -> u32 {
    let r1 = &mut *x;
    let r2 = &mut *x; //~ ERROR cannot borrow
    *r1 + *r2
}
