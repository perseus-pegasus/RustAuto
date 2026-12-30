//@ mode: run-pass
//@ targets: tricore-tc162-unknown-none-eabi
//@ compile-flags: -C opt-level=2
//@ expected-d2: 75
#![no_std]
#![no_main]

use core::hint::black_box;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    loop {}
}

trait Step {
    fn apply(&self, x: u32) -> u32;
}

struct AddK(u32);
struct MulK(u32);

impl Step for AddK {
    #[inline(never)]
    fn apply(&self, x: u32) -> u32 {
        x.wrapping_add(self.0)
    }
}

impl Step for MulK {
    #[inline(never)]
    fn apply(&self, x: u32) -> u32 {
        x.wrapping_mul(self.0)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> u32 {
    let s1 = AddK(5);
    let s2 = MulK(3);
    let s3 = AddK(15);
    let steps: [&dyn Step; 3] = [black_box(&s1), black_box(&s2), black_box(&s3)];
    let mut acc = black_box(15u32);
    for step in steps {
        acc = step.apply(acc);
    }
    // ((15 + 5) * 3) + 15 = 75
    black_box(acc)
}
