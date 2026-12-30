#![cfg_attr(any(target_arch = "tricore", target_arch = "rh850"), no_std)]
#![cfg_attr(any(target_arch = "tricore", target_arch = "rh850"), no_main)]

use core::cell::Cell;
use core::hint::black_box;
use core::mem::{MaybeUninit, align_of, replace, size_of, swap};
use core::num::NonZeroU32;
use core::ptr::{read_unaligned, read_volatile, write_volatile};

#[cfg(any(target_arch = "tricore", target_arch = "rh850"))]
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

// FLS-04.02: Integer arithmetic (checked, wrapping, saturating, overflowing),
// shifts, rotations, bit counts, 64-bit and 128-bit arithmetic.
#[inline(never)]
#[unsafe(no_mangle)]
pub fn fls_04_02_integer_arithmetic() -> u32 {
    let mut h: u32 = 0x811C_9DC5;

    let a8 = black_box(200u8);
    let b8 = black_box(100u8);
    h = mix(h, a8.wrapping_add(b8) as u32);
    h = mix(h, a8.saturating_add(b8) as u32);
    h = mix(h, a8.checked_add(b8).unwrap_or(0xFF) as u32);
    let (ov8, fl8) = a8.overflowing_add(b8);
    h = mix(h, (ov8 as u32) | ((fl8 as u32) << 8));

    let s8 = black_box(-100i8);
    let t8 = black_box(-50i8);
    h = mix(h, s8.wrapping_add(t8) as u8 as u32);
    h = mix(h, s8.saturating_add(t8) as u8 as u32);
    h = mix(h, s8.checked_sub(black_box(27i8)).unwrap_or(0) as u8 as u32);
    let (ov_s8, fl_s8) = s8.overflowing_sub(black_box(29i8));
    h = mix(h, (ov_s8 as u8 as u32) | ((fl_s8 as u32) << 8));

    let a16 = black_box(50_000u16);
    let b16 = black_box(20_000u16);
    h = mix(h, a16.wrapping_add(b16) as u32);
    h = mix(h, a16.saturating_add(b16) as u32);
    h = mix(h, a16.wrapping_mul(black_box(3u16)) as u32);
    let s16 = black_box(-30_000i16);
    h = mix(h, (s16 / black_box(7i16)) as i32 as u32);
    h = mix(h, (s16 % black_box(7i16)) as i32 as u32);
    h = mix(h, i16::MIN.saturating_sub(black_box(1i16)) as i32 as u32);

    let a32 = black_box(0x8000_0015u32);
    let b32 = black_box(0x0000_0007u32);
    h = mix(h, a32.wrapping_add(black_box(u32::MAX)));
    h = mix(h, a32.saturating_mul(black_box(3u32)));
    h = mix(h, a32.checked_div(b32).unwrap_or(0));
    h = mix(h, a32 % b32);
    let s32 = black_box(-1_234_567i32);
    let d32 = black_box(97i32);
    h = mix(h, (s32 / d32) as u32);
    h = mix(h, (s32 % d32) as u32);
    h = mix(h, a32.rotate_left(black_box(7)));
    h = mix(h, a32.rotate_right(black_box(11)));
    h = mix(h, a32.leading_zeros());
    h = mix(h, a32.trailing_zeros());
    h = mix(h, a32.count_ones());
    h = mix(h, a32.swap_bytes());
    h = mix(h, a32 << black_box(5));
    h = mix(h, a32 >> black_box(3));
    h = mix(h, (s32 >> black_box(4)) as u32);

    let a64 = black_box(0x0123_4567_89AB_CDEFu64);
    let b64 = black_box(0x0000_0000_0001_0023u64);
    h = mix_u64(h, a64.wrapping_add(black_box(u64::MAX)));
    h = mix_u64(h, a64.saturating_sub(black_box(0x1000_0000_0000_0000u64)));
    h = mix_u64(h, a64.wrapping_mul(b64));
    h = mix_u64(h, a64 / b64);
    h = mix_u64(h, a64 % b64);
    h = mix_u64(h, a64 << black_box(33));
    h = mix_u64(h, a64 >> black_box(31));
    h = mix_u64(h, a64.rotate_left(black_box(19)));
    let s64 = black_box(-98_765_432_109_876i64);
    let d64 = black_box(12_345i64);
    h = mix_u64(h, (s64 / d64) as u64);
    h = mix_u64(h, (s64 % d64) as u64);
    h = mix_u64(h, (s64 >> black_box(35)) as u64);
    h = mix(h, (i64::MIN.checked_div(-1).is_none()) as u32);

    let a128 = black_box(0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210u128);
    let b128 = black_box(0x0000_0000_0000_0003_0000_0000_0000_0007u128);
    h = mix_u128(h, a128.wrapping_add(b128));
    h = mix_u128(h, a128.wrapping_sub(b128));
    h = mix_u128(h, a128.wrapping_mul(black_box(0x1000_0003u128)));
    h = mix_u128(h, a128 / b128);
    h = mix_u128(h, a128 % b128);
    h = mix_u128(h, a128 << black_box(65));
    h = mix_u128(h, a128 >> black_box(63));
    let s128 = black_box(-1_000_000_000_000_000_000_000_000i128);
    let d128 = black_box(97_656_251i128);
    h = mix_u128(h, (s128 / d128) as u128);
    h = mix_u128(h, (s128 % d128) as u128);
    h = mix(h, (u128::MAX.checked_add(1).is_none()) as u32);

    h
}

// FLS-04.03: IEEE-754 f32 & f64 arithmetic, edge cases, comparisons, casts.
// Note: Avoids f32 subnormal arithmetic because TriCore ADD.F is FTZ (KB-004).
#[inline(never)]
#[unsafe(no_mangle)]
pub fn fls_04_03_float_ieee754() -> u32 {
    let mut h: u32 = 0x811C_9DC5;

    let x32 = black_box(12.5f32);
    let y32 = black_box(-3.25f32);
    h = mix(h, (x32 + y32).to_bits());
    h = mix(h, (x32 - y32).to_bits());
    h = mix(h, (x32 * y32).to_bits());
    h = mix(h, (black_box(10.0f32) / black_box(4.0f32)).to_bits());

    let pz32 = black_box(0.0f32);
    let nz32 = black_box(-0.0f32);
    let nan32 = black_box(f32::NAN);
    let pinf32 = black_box(f32::INFINITY);
    let ninf32 = black_box(f32::NEG_INFINITY);
    let cmp32 = ((pz32 == nz32) as u32)
        | (((nan32 != nan32) as u32) << 1)
        | (((!(nan32 < x32)) as u32) << 2)
        | (((!(nan32 > y32)) as u32) << 3)
        | (((pinf32 > black_box(1.0e30f32)) as u32) << 4)
        | (((ninf32 < black_box(-1.0e30f32)) as u32) << 5)
        | (((nz32.to_bits() >> 31) & 1) << 6);
    h = mix(h, cmp32);

    h = mix(h, (black_box(-42.9f32) as i32) as u32);
    h = mix(h, black_box(42.9f32) as u32);
    h = mix(h, (black_box(-1024i32) as f32).to_bits());
    h = mix(h, (black_box(2049u32) as f32).to_bits());
    h = mix(h, f32::from_bits(black_box(3.75f32).to_bits()).to_bits());

    let x64 = black_box(123.5f64);
    let y64 = black_box(-17.25f64);
    h = mix_u64(h, (x64 + y64).to_bits());
    h = mix_u64(h, (x64 - y64).to_bits());
    h = mix_u64(h, (x64 * y64).to_bits());
    h = mix_u64(h, (black_box(81.0f64) / black_box(4.0f64)).to_bits());

    let nan64 = black_box(f64::NAN);
    let pinf64 = black_box(f64::INFINITY);
    let ninf64 = black_box(f64::NEG_INFINITY);
    let cmp64 = ((black_box(0.0f64) == black_box(-0.0f64)) as u32)
        | (((nan64 != nan64) as u32) << 1)
        | (((!(nan64 <= x64)) as u32) << 2)
        | (((pinf64 > black_box(1.0e200f64)) as u32) << 3)
        | (((ninf64 < black_box(-1.0e200f64)) as u32) << 4);
    h = mix(h, cmp64);

    h = mix_u64(h, (black_box(-98765.875f64) as i64) as u64);
    h = mix_u64(h, black_box(98765.875f64) as u64);
    h = mix_u64(h, (black_box(-123_456i64) as f64).to_bits());
    h = mix_u64(h, (black_box(654_321u64) as f64).to_bits());
    h = mix_u64(h, (black_box(3.5f32) as f64).to_bits());
    h = mix(h, (black_box(7.25f64) as f32).to_bits());

    h
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CLayout {
    tag: u8,
    pad_ok: u16,
    val: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct PackedLayout {
    a: u8,
    b: u32,
    c: u16,
}

#[repr(align(16))]
struct Align16 {
    words: [u32; 4],
}

#[derive(Clone, Copy)]
enum Packet {
    Empty,
    Byte(u8),
    Pair(i16, i16),
    Word(u32),
}

#[inline(never)]
fn dense_match(code: u32) -> u32 {
    match code {
        0 => 11,
        1 => 23,
        2 => 37,
        3 => 53,
        4 => 71,
        5 => 97,
        6 => 113,
        7 => 131,
        8 => 149,
        9 => 173,
        10 => 191,
        11 => 211,
        _ => 257,
    }
}

// FLS-05.03: Tagged enums, niche optimizations, dense match jump table,
// repr(C), repr(C, packed), and repr(align(16)).
#[inline(never)]
#[unsafe(no_mangle)]
pub fn fls_05_03_enums_niches_layout() -> u32 {
    let mut h: u32 = 0x811C_9DC5;

    let nz_sz = size_of::<Option<NonZeroU32>>() as u32;
    let ref_sz = size_of::<Option<&u32>>() as u32;
    h = mix(h, nz_sz);
    h = mix(h, (nz_sz == size_of::<u32>() as u32) as u32);
    h = mix(h, (ref_sz == size_of::<&u32>() as u32) as u32);

    let c_sz = size_of::<CLayout>() as u32;
    let p_sz = size_of::<PackedLayout>() as u32;
    let a_al = align_of::<Align16>() as u32;
    h = mix(h, c_sz);
    h = mix(h, p_sz);
    h = mix(h, a_al);

    let pk = black_box(PackedLayout {
        a: 0x5A,
        b: 0x1234_5678,
        c: 0xBEEF,
    });
    let pk_ptr = &raw const pk;
    let (pa, pb, pc) = unsafe {
        (
            read_unaligned(&raw const (*pk_ptr).a),
            read_unaligned(&raw const (*pk_ptr).b),
            read_unaligned(&raw const (*pk_ptr).c),
        )
    };
    h = mix(h, pa as u32);
    h = mix(h, pb);
    h = mix(h, pc as u32);

    let al16 = black_box(Align16 {
        words: [10, 20, 30, 40],
    });
    let ptr_aligned = ((&raw const al16 as usize) & 0xF) == 0;
    h = mix(h, ptr_aligned as u32);
    h = mix(h, al16.words[3]);

    let pkts = [
        Packet::Empty,
        Packet::Byte(17),
        Packet::Pair(-5, 29),
        Packet::Word(0xCAFE_BABE),
    ];
    for p in pkts.iter().copied() {
        let v = match black_box(p) {
            Packet::Empty => 1,
            Packet::Byte(b) => b as u32 * 3,
            Packet::Pair(x, y) => (x as i32 + y as i32) as u32,
            Packet::Word(w) => w ^ 0x55AA_55AA,
        };
        h = mix(h, v);
    }

    for i in 0..13u32 {
        h = mix(h, dense_match(black_box(i)));
    }

    h
}

trait Evaluator {
    fn eval(&self, x: u32) -> u32;
}

struct Scale(u32);
struct ShiftAdd {
    shift: u32,
    add: u32,
}
struct XorMask(u32);

impl Evaluator for Scale {
    #[inline(never)]
    fn eval(&self, x: u32) -> u32 {
        x.wrapping_mul(self.0)
    }
}

impl Evaluator for ShiftAdd {
    #[inline(never)]
    fn eval(&self, x: u32) -> u32 {
        (x << (self.shift & 7)).wrapping_add(self.add)
    }
}

impl Evaluator for XorMask {
    #[inline(never)]
    fn eval(&self, x: u32) -> u32 {
        x ^ self.0
    }
}

struct PairGen<T, U> {
    left: T,
    right: U,
}

#[inline(never)]
fn generic_fold<T: Copy, F: FnMut(u32, T) -> u32>(items: &[T], init: u32, mut f: F) -> u32 {
    let mut acc = init;
    for &it in items {
        acc = f(acc, it);
    }
    acc
}

#[inline(never)]
fn call_once_boxed<F: FnOnce(u32) -> u32>(v: u32, f: F) -> u32 {
    f(v)
}

// FLS-06.05: Generics, trait objects/vtables, Fn/FnMut/FnOnce closures,
// slice windows/chunks, and iterator chains.
#[inline(never)]
#[unsafe(no_mangle)]
pub fn fls_06_05_generics_dyn_closures() -> u32 {
    let mut h: u32 = 0x811C_9DC5;

    let s = Scale(7);
    let sa = ShiftAdd { shift: 2, add: 13 };
    let xm = XorMask(0xA55A_00FF);
    let objs: [&dyn Evaluator; 3] = [black_box(&s), black_box(&sa), black_box(&xm)];
    for (idx, obj) in objs.iter().enumerate() {
        h = mix(h, obj.eval(black_box(19u32 + idx as u32)));
    }

    let pg = PairGen {
        left: black_box(0x1357u16),
        right: black_box(0x2468_ACE0u32),
    };
    h = mix(h, pg.left as u32 ^ pg.right);

    let data = [3u32, 6, 9, 12, 15, 18, 21];
    let mut count = 0u32;
    let folded = generic_fold(black_box(&data[1..6]), h, |acc, x| {
        count += 1;
        mix(acc, x.wrapping_add(count))
    });
    h = mix(folded, count);

    let factor = black_box(5u32);
    h = mix(h, call_once_boxed(black_box(11u32), move |v| v * factor + 3));

    let fn_ref: &dyn Fn(u32) -> u32 = &|v| v.wrapping_mul(3).wrapping_add(1);
    h = mix(h, black_box(fn_ref)(black_box(14)));

    let iter_sum: u32 = data
        .iter()
        .copied()
        .enumerate()
        .filter(|(i, _)| i % 2 == 0)
        .map(|(i, v)| v.wrapping_add((i as u32) * 10))
        .fold(0u32, |a, b| a.wrapping_add(b));
    h = mix(h, iter_sum);

    for win in data.windows(3) {
        h = mix(h, win[0].wrapping_add(win[1]).wrapping_add(win[2]));
    }
    for ch in data.chunks(2) {
        h = mix(h, ch.iter().copied().sum::<u32>());
    }

    h
}

struct TraceDrop<'a> {
    tag: u32,
    log: &'a Cell<u32>,
}

impl Drop for TraceDrop<'_> {
    fn drop(&mut self) {
        let cur = self.log.get();
        self.log.set(cur.wrapping_mul(16).wrapping_add(self.tag));
    }
}

struct FieldOrder<'a> {
    _first: TraceDrop<'a>,
    _second: TraceDrop<'a>,
}

#[inline(never)]
fn drop_early_return(log: &Cell<u32>, early: bool) -> u32 {
    let _outer = TraceDrop { tag: 1, log };
    if early {
        let _inner = TraceDrop { tag: 2, log };
        return 7;
    }
    let _tail = TraceDrop { tag: 3, log };
    9
}

// FLS-07.03: Deterministic RAII Drop order across scopes, early return,
// labeled loop break, continue, and struct field declaration order.
#[inline(never)]
#[unsafe(no_mangle)]
pub fn fls_07_03_drop_order_control_flow() -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    let log = Cell::new(0u32);

    {
        let _g1 = TraceDrop { tag: 1, log: &log };
        {
            let _g2 = TraceDrop { tag: 2, log: &log };
            let _g3 = TraceDrop { tag: 3, log: &log };
        }
        let _g4 = TraceDrop { tag: 4, log: &log };
    }
    h = mix(h, log.get()); // 0x3241

    log.set(0);
    let r1 = drop_early_return(&log, black_box(true));
    h = mix(h, r1 ^ log.get()); // 0x21

    log.set(0);
    let r2 = drop_early_return(&log, black_box(false));
    h = mix(h, r2 ^ log.get()); // 0x31

    log.set(0);
    let mut loop_sum = 0u32;
    'outer: for i in 0..4u32 {
        let _o = TraceDrop {
            tag: 0xA + i,
            log: &log,
        };
        for j in 0..4u32 {
            let _in = TraceDrop { tag: j, log: &log };
            if j == 1 && i == 0 {
                continue;
            }
            loop_sum = loop_sum.wrapping_add(i * 10 + j);
            if i == 1 && j == 2 {
                break 'outer;
            }
        }
    }
    h = mix(h, loop_sum);
    h = mix(h, log.get());

    log.set(0);
    {
        let _fo = FieldOrder {
            _first: TraceDrop { tag: 5, log: &log },
            _second: TraceDrop { tag: 6, log: &log },
        };
    }
    h = mix(h, log.get()); // 0x56 (declaration order)

    h
}

// FLS-15.16: MaybeUninit initialization, volatile MMIO ordering,
// raw pointer arithmetic, and mem::swap / mem::replace.
#[inline(never)]
#[unsafe(no_mangle)]
pub fn fls_15_16_memory_maybeuninit_volatile() -> u32 {
    let mut h: u32 = 0x811C_9DC5;

    let mut uninit = MaybeUninit::<[u32; 8]>::uninit();
    let ptr = uninit.as_mut_ptr() as *mut u32;
    for i in 0..8usize {
        unsafe {
            ptr.add(i)
                .write(black_box((i as u32 + 1).wrapping_mul(0x111)));
        }
    }
    let init = unsafe { uninit.assume_init() };
    for &v in &init {
        h = mix(h, v);
    }

    let base = init.as_ptr();
    let end = unsafe { base.add(6) };
    let dist = unsafe { end.offset_from(base.add(2)) };
    h = mix(h, dist as u32);

    let mut slot = black_box(0x1020_3040u32);
    let slot_ptr = &raw mut slot;
    unsafe {
        let v0 = read_volatile(slot_ptr);
        write_volatile(slot_ptr, v0.wrapping_add(0x0102_0304));
        let v1 = read_volatile(slot_ptr);
        write_volatile(slot_ptr, v1 ^ 0x0F0F_0F0F);
        h = mix(h, read_volatile(slot_ptr));
    }

    let mut x = black_box(111u32);
    let mut y = black_box(222u32);
    swap(&mut x, &mut y);
    let old = replace(&mut x, black_box(333u32));
    h = mix(h, old);
    h = mix(h, x);
    h = mix(h, y);

    h
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> u32 {
    let mut acc: u32 = 0x811C_9DC5;
    acc = mix(acc, fls_04_02_integer_arithmetic());
    acc = mix(acc, fls_04_03_float_ieee754());
    acc = mix(acc, fls_05_03_enums_niches_layout());
    acc = mix(acc, fls_06_05_generics_dyn_closures());
    acc = mix(acc, fls_07_03_drop_order_control_flow());
    acc = mix(acc, fls_15_16_memory_maybeuninit_volatile());
    black_box(acc)
}

#[cfg(not(any(target_arch = "tricore", target_arch = "rh850")))]
fn main() {
    println!("{}", rust_main());
}
