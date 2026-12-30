//@ mode: check-pass
//@ targets: tricore-tc18-unknown-none-eabi,rh850-g4mh-unknown-none-eabi
#![no_std]

use core::cell::{Cell, UnsafeCell};

pub struct Guard<'a> {
    cell: &'a Cell<u32>,
}

impl Guard<'_> {
    pub fn bump(&self, delta: u32) -> u32 {
        let next = self.cell.get().wrapping_add(delta);
        self.cell.set(next);
        next
    }
}

pub fn reborrow_nll(buf: &mut [u32; 4]) -> u32 {
    let r = &mut buf[0];
    *r = 7;
    // NLL ends mutable borrow before immutable read.
    let v = buf[0] + buf[1];
    let cell = Cell::new(v);
    let g = Guard { cell: &cell };
    let u = UnsafeCell::new(g.bump(3));
    unsafe { *u.get() }
}
