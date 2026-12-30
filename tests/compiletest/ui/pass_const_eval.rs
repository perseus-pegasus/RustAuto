//@ mode: check-pass
//@ targets: tricore-tc18-unknown-none-eabi,rh850-g4mh-unknown-none-eabi
#![no_std]

pub const fn fib_const(n: usize) -> u32 {
    let mut a = 0u32;
    let mut b = 1u32;
    let mut i = 0;
    while i < n {
        let next = a + b;
        a = b;
        b = next;
        i += 1;
    }
    a
}

pub struct Ring<T, const N: usize> {
    pub data: [T; N],
}

pub const FIB_8_LEN: usize = fib_const(8) as usize;
pub static TABLE: Ring<u32, FIB_8_LEN> = Ring { data: [0; FIB_8_LEN] };
