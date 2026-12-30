//@ mode: check-pass
//@ targets: tricore-tc18-unknown-none-eabi,rh850-g4mh-unknown-none-eabi
#![no_std]

unsafe extern "C" {
    fn external_hw_read(addr: *const u32) -> u32;
}

#[unsafe(no_mangle)]
pub extern "C" fn read_mmio(slot: &mut u32) -> u32 {
    let rptr = &raw const *slot;
    let wptr = &raw mut *slot;
    unsafe {
        let v = external_hw_read(rptr);
        wptr.write_volatile(v);
        v
    }
}
