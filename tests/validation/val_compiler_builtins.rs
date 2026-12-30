#![cfg_attr(target_arch = "tricore", no_std)]
#![cfg_attr(target_arch = "tricore", no_main)]

use core::hint::black_box;
use core::ptr::{copy, copy_nonoverlapping, write_bytes};

#[cfg(target_arch = "tricore")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}

#[inline(always)]
fn mix(acc: u32, val: u32) -> u32 {
    (acc ^ val).wrapping_mul(0x0100_0193)
}

#[inline(always)]
fn mix_u64(acc: u32, val: u64) -> u32 {
    mix(mix(acc, val as u32), (val >> 32) as u32)
}

#[inline(always)]
fn mix_u128(acc: u32, val: u128) -> u32 {
    mix_u64(mix_u64(acc, val as u64), (val >> 64) as u64)
}

#[inline(never)]
#[unsafe(no_mangle)]
pub fn audit_int64_builtins() -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    let u_nums = [0u64, 1, 7, 0x1_0000_0003, u64::MAX / 2, u64::MAX];
    let u_dens = [1u64, 3, 97, 0x0001_0001, u64::MAX / 3, u64::MAX];
    for &n in &u_nums {
        for &d in &u_dens {
            let nb = black_box(n);
            let db = black_box(d);
            h = mix_u64(h, nb / db);
            h = mix_u64(h, nb % db);
        }
    }

    let i_nums = [i64::MIN, -1_000_000_000_003i64, -1, 0, 1, i64::MAX];
    let i_dens = [-97i64, -3, 2, 17, 1_000_003, i64::MAX];
    for &n in &i_nums {
        for &d in &i_dens {
            let nb = black_box(n);
            let db = black_box(d);
            if nb == i64::MIN && db == -1 {
                continue;
            }
            h = mix_u64(h, (nb / db) as u64);
            h = mix_u64(h, (nb % db) as u64);
        }
    }

    let val = black_box(0x89AB_CDEF_0123_4567u64);
    let sval = black_box(-0x1234_5678_9ABC_DEF0i64);
    for &sh in &[0u32, 1, 31, 32, 33, 63] {
        let sb = black_box(sh);
        h = mix_u64(h, val << sb);
        h = mix_u64(h, val >> sb);
        h = mix_u64(h, (sval >> sb) as u64);
    }
    h
}

#[inline(never)]
#[unsafe(no_mangle)]
pub fn audit_int128_builtins() -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    let a = black_box(0xFEDC_BA98_7654_3210_0123_4567_89AB_CDEFu128);
    let b = black_box(0x0000_0000_0000_0005_0000_0000_0000_000Bu128);
    h = mix_u128(h, a.wrapping_add(b));
    h = mix_u128(h, a.wrapping_sub(b));
    h = mix_u128(h, a.wrapping_mul(black_box(0x1_0000_0007u128)));
    h = mix_u128(h, a / b);
    h = mix_u128(h, a % b);
    for &sh in &[0u32, 1, 63, 64, 65, 127] {
        let sb = black_box(sh);
        h = mix_u128(h, a << sb);
        h = mix_u128(h, a >> sb);
    }
    let sa = black_box(-1_234_567_890_123_456_789_012_345i128);
    let sd = black_box(987_654_321_098i128);
    h = mix_u128(h, (sa / sd) as u128);
    h = mix_u128(h, (sa % sd) as u128);
    h
}

#[inline(never)]
#[unsafe(no_mangle)]
pub fn audit_f64_builtins() -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    let a = black_box(1234.5625f64);
    let b = black_box(-45.125f64);
    let sub = black_box(f64::from_bits(1));
    let nan = black_box(f64::NAN);
    let pinf = black_box(f64::INFINITY);
    let ninf = black_box(f64::NEG_INFINITY);

    h = mix_u64(h, (a + b).to_bits());
    h = mix_u64(h, (a - b).to_bits());
    h = mix_u64(h, (a * b).to_bits());
    h = mix_u64(h, (a / black_box(8.0f64)).to_bits());
    h = mix_u64(h, (sub + sub).to_bits());
    h = mix_u64(h, (black_box(0.0f64) + sub).to_bits());

    let flags = ((black_box(0.0f64) == black_box(-0.0f64)) as u32)
        | (((nan != nan) as u32) << 1)
        | (((!(nan < a)) as u32) << 2)
        | (((pinf > black_box(1.0e300f64)) as u32) << 3)
        | (((ninf < black_box(-1.0e300f64)) as u32) << 4)
        | (((sub > black_box(0.0f64)) as u32) << 5);
    h = mix(h, flags);

    h = mix(h, (black_box(-321.9f64) as i32) as u32);
    h = mix(h, black_box(321.9f64) as u32);
    h = mix_u64(h, (black_box(-987_654.75f64) as i64) as u64);
    h = mix_u64(h, black_box(987_654.75f64) as u64);
    h = mix_u64(h, (black_box(-42i32) as f64).to_bits());
    h = mix_u64(h, (black_box(42u32) as f64).to_bits());
    h = mix_u64(h, (black_box(-123_456_789i64) as f64).to_bits());
    h = mix_u64(h, (black_box(123_456_789u64) as f64).to_bits());
    h = mix_u64(h, (black_box(2.75f32) as f64).to_bits());
    h = mix(h, (black_box(6.5f64) as f32).to_bits());
    h
}

#[inline(never)]
#[unsafe(no_mangle)]
pub fn audit_mem_builtins() -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    let mut src = [0u8; 80];
    let mut dst = [0u8; 80];
    for (i, b) in src.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(37).wrapping_add(11);
    }

    let lens = [0usize, 1, 2, 3, 4, 7, 8, 15, 16, 31, 64, 65];
    for &len in &lens {
        let off = len & 3;
        let lb = black_box(len);
        unsafe {
            write_bytes(dst.as_mut_ptr().add(off), 0xA5, lb);
            copy_nonoverlapping(src.as_ptr().add(off), dst.as_mut_ptr().add(off), lb);
        }
        let eq = black_box(&dst[off..off + lb]) == black_box(&src[off..off + lb]);
        h = mix(h, eq as u32);
        h = mix(h, dst[off] as u32);
        if lb > 0 {
            h = mix(h, dst[off + lb - 1] as u32);
        }

        // Forward and backward overlapping memmove
        unsafe {
            copy(dst.as_ptr().add(off), dst.as_mut_ptr().add(off + 3), lb);
            copy(dst.as_ptr().add(off + 3), dst.as_mut_ptr().add(off), lb);
        }
        let eq2 = black_box(&dst[off..off + lb]) == black_box(&src[off..off + lb]);
        h = mix(h, eq2 as u32);
    }

    // Exercise memcmp inequality paths
    let mut alt = src;
    alt[17] ^= 0x01;
    let cmp_lt = black_box(&src[..32]) < black_box(&alt[..32]);
    let cmp_eq = black_box(&src[..17]) == black_box(&alt[..17]);
    h = mix(h, (cmp_lt as u32) | ((cmp_eq as u32) << 1));
    h
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> u32 {
    let mut acc: u32 = 0x811C_9DC5;
    acc = mix(acc, audit_int64_builtins());
    acc = mix(acc, audit_int128_builtins());
    acc = mix(acc, audit_f64_builtins());
    acc = mix(acc, audit_mem_builtins());
    black_box(acc)
}

#[cfg(not(target_arch = "tricore"))]
fn main() {
    println!("{}", rust_main());
}
