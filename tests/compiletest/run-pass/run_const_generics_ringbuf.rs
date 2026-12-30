//@ mode: run-pass
//@ targets: tricore-tc162-unknown-none-eabi
//@ compile-flags: -C opt-level=2
//@ expected-d2: 42
#![no_std]
#![no_main]

use core::hint::black_box;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    loop {}
}

struct RingBuf<const N: usize> {
    buf: [u32; N],
    head: usize,
    tail: usize,
}

impl<const N: usize> RingBuf<N> {
    const fn new() -> Self {
        Self {
            buf: [0; N],
            head: 0,
            tail: 0,
        }
    }

    fn push(&mut self, v: u32) {
        self.buf[self.head] = v;
        self.head = (self.head + 1) % N;
    }

    fn pop(&mut self) -> u32 {
        let v = self.buf[self.tail];
        self.tail = (self.tail + 1) % N;
        v
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> u32 {
    let mut rb = RingBuf::<4>::new();
    rb.push(black_box(10));
    rb.push(black_box(12));
    rb.push(black_box(20));
    let a = rb.pop();
    let b = rb.pop();
    let c = rb.pop();
    black_box(a + b + c)
}
