#![cfg_attr(any(target_arch = "tricore", target_arch = "rh850"), no_std)]
#![cfg_attr(any(target_arch = "tricore", target_arch = "rh850"), no_main)]
#![feature(custom_test_frameworks)]
#![test_runner(harness::run_tests)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

#[path = "nostd_test_harness.rs"]
mod harness;

#[cfg(any(target_arch = "tricore", target_arch = "rh850"))]
#[global_allocator]
static ALLOC: harness::FreeListAlloc = harness::FreeListAlloc::new();

#[cfg(not(any(target_arch = "tricore", target_arch = "rh850")))]
#[global_allocator]
static ALLOC: harness::FreeListAlloc = harness::FreeListAlloc::new();

#[cfg(any(target_arch = "tricore", target_arch = "rh850"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}

#[inline]
fn live_bytes() -> usize {
    ALLOC.live_bytes()
}

struct FmtBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> FmtBuf<N> {
    const fn new() -> Self {
        Self {
            buf: [0u8; N],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl<const N: usize> core::fmt::Write for FmtBuf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        if self.len + bytes.len() > N {
            return Err(core::fmt::Error);
        }
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        Ok(())
    }
}

// =========================================================================
// 12 core::* test cases
// =========================================================================

#[test_case]
fn core_fmt_integers_radix_pad() -> bool {
    use core::fmt::Write;
    let mut b = FmtBuf::<64>::new();
    if write!(b, "{:08x}|{:>5}|{:+}|{:#b}", 0xDEADu32, 42i32, 7i32, 0b1010u8).is_err() {
        return false;
    }
    b.as_str() == "0000dead|   42|+7|0b1010"
}

#[test_case]
fn core_str_utf8_and_split() -> bool {
    let raw = [0xC3u8, 0xA9, b',', b'o', b'k'];
    let s = match core::str::from_utf8(&raw) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let mut it = s.split(',');
    let a = it.next();
    let b = it.next();
    let c = it.next();
    let bad = core::hint::black_box([0xFFu8, 0xFE]);
    a == Some("é")
        && b == Some("ok")
        && c.is_none()
        && s.chars().count() == 4
        && core::str::from_utf8(&bad).is_err()
}

#[test_case]
fn core_slice_sort_and_search() -> bool {
    let mut arr = [42i32, -5, 19, 0, 19, 100, -20, 7];
    arr.sort_unstable();
    let sorted_ok = arr == [-20, -5, 0, 7, 19, 19, 42, 100];
    let bs_hit = matches!(arr.binary_search(&42), Ok(6));
    let bs_miss = matches!(arr.binary_search(&10), Err(4));
    arr.rotate_left(3);
    sorted_ok && bs_hit && bs_miss && arr[0] == 7 && arr[7] == 0
}

#[test_case]
fn core_iter_adapters() -> bool {
    let a = [1u32, 2, 3, 4, 5, 6];
    let b = [10u32, 20, 30, 40, 50, 60];
    let sum: u32 = a
        .iter()
        .zip(b.iter())
        .filter(|&(x, _)| x % 2 == 0)
        .map(|(x, y)| x * y)
        .take(2)
        .sum();
    let folded = a.iter().copied().enumerate().fold(0u32, |acc, (i, v)| {
        acc.wrapping_add(v.wrapping_mul(i as u32 + 1))
    });
    // sum = 2*20 + 4*40 = 200; folded = 1*1+2*2+3*3+4*4+5*5+6*6 = 91
    sum == 200 && folded == 91
}

#[test_case]
fn core_num_parsing_and_bits() -> bool {
    let p1 = i32::from_str_radix("-1a", 16);
    let p2 = u64::from_str_radix("10110", 2);
    let p3 = u32::from_str_radix("zzzz", 16);
    p1 == Ok(-26)
        && p2 == Ok(22)
        && p3.is_err()
        && 64u32.ilog2() == 6
        && 82u32.isqrt() == 9
        && 0b1011_0100u8.count_ones() == 4
        && 0x1234_5678u32.swap_bytes() == 0x7856_3412
}

#[test_case]
fn core_cell_refcell_borrows() -> bool {
    use core::cell::{Cell, RefCell};
    let c = Cell::new(10u32);
    c.set(c.get() + 5);
    let rc = RefCell::new([1u32, 2, 3]);
    {
        let mut bm = rc.borrow_mut();
        bm[1] = 20;
    }
    let try_ok = match rc.try_borrow_mut() {
        Ok(mut bm) => {
            bm[2] = 30;
            true
        }
        Err(_) => false,
    };
    let conflict_err = {
        let _r1 = rc.borrow();
        rc.try_borrow_mut().is_err()
    };
    let sum: u32 = rc.borrow().iter().sum();
    c.get() == 15 && try_ok && conflict_err && sum == 51
}

#[test_case]
fn core_mem_pin_manually_drop() -> bool {
    use core::mem::{ManuallyDrop, offset_of, replace, swap};
    use core::pin::Pin;
    #[repr(C)]
    struct Pair {
        a: u16,
        b: u32,
    }
    let off_b = offset_of!(Pair, b);
    let mut x = 11u32;
    let mut y = 22u32;
    swap(&mut x, &mut y);
    let prev = replace(&mut x, 99);
    let mut val = 5u32;
    let mut pinned = Pin::new(&mut val);
    *pinned.as_mut() += 7;
    let md = ManuallyDrop::new(Pair { a: 3, b: 4 });
    off_b == 4 && prev == 22 && x == 99 && y == 11 && *pinned == 12 && md.a == 3 && md.b == 4
}

#[test_case]
fn core_option_result_combinators() -> bool {
    let o: Option<u32> = Some(6u32).filter(|&v| v > 3).and_then(|v| v.checked_mul(7));
    let r: Result<u32, u8> = Ok::<u32, u8>(10)
        .map(|v| v + 5)
        .and_then(|v| if v > 12 { Ok(v * 2) } else { Err(1) });
    let e: Result<u32, u8> = Err::<u32, u8>(4).or_else(|c| Ok(c as u32 + 10));
    o == Some(42) && r == Ok(30) && e == Ok(14) && None::<u32>.unwrap_or(9) == 9
}

#[test_case]
fn core_array_and_ops_range() -> bool {
    let arr: [u32; 5] = core::array::from_fn(|i| (i as u32 + 1) * (i as u32 + 1));
    let mapped = arr.map(|v| v + 1);
    let r = 10u32..=20u32;
    arr == [1, 4, 9, 16, 25]
        && mapped[4] == 26
        && r.contains(&10)
        && r.contains(&20)
        && !r.contains(&21)
}

#[test_case]
fn core_cmp_ordering_and_clamp() -> bool {
    use core::cmp::Ordering;
    let ord = 3u32.cmp(&5).then_with(|| 9u32.cmp(&1));
    let ord2 = 5u32.cmp(&5).then(Ordering::Greater);
    ord == Ordering::Less
        && ord2 == Ordering::Greater
        && (-5i32).clamp(0, 10) == 0
        && 25i32.clamp(0, 10) == 10
        && 7i32.clamp(0, 10) == 7
}

#[test_case]
fn core_ascii_and_char_methods() -> bool {
    let b = b'a';
    let up = b.to_ascii_uppercase();
    let ch = '9';
    up == b'A'
        && b.eq_ignore_ascii_case(&b'A')
        && ch.to_digit(10) == Some(9)
        && 'é'.len_utf8() == 2
        && 'A'.is_ascii_alphabetic()
}

#[test_case]
fn core_ptr_nonnull_and_align() -> bool {
    use core::ptr::NonNull;
    #[repr(C, align(16))]
    struct Align16(u32);
    let mut v = Align16(77);
    let nn = NonNull::from(&mut v);
    let offset = nn.as_ptr().align_offset(16);
    // SAFETY: `nn` was created from live local mutable reference `v`.
    let read_back = unsafe { nn.as_ref().0 };
    offset == 0 && read_back == 77
}

// =========================================================================
// 12 alloc::* test cases (each verifies zero net leaked bytes on drop)
// =========================================================================

trait Val {
    fn val(&self) -> u32;
}
struct AddVal(u32);
impl Val for AddVal {
    fn val(&self) -> u32 {
        self.0 + 10
    }
}

#[test_case]
fn alloc_box_and_dyn_trait() -> bool {
    use alloc::boxed::Box;
    let before = live_bytes();
    let ok = {
        let b: Box<dyn Val> = Box::new(AddVal(32));
        let ok1 = b.val() == 42;
        let arr: Box<[u32]> = Box::new([1, 2, 3, 4]);
        ok1 && arr.iter().sum::<u32>() == 10
    };
    ok && live_bytes() == before
}

#[test_case]
fn alloc_vec_growth_and_realloc() -> bool {
    use alloc::vec::Vec;
    let before = live_bytes();
    let ok = {
        let mut v: Vec<u32> = Vec::new();
        for i in 0u32..40u32 {
            v.push(i * 3);
        }
        let s1: u32 = v.iter().sum();
        v.retain(|x| x % 2 == 0);
        let s2: u32 = v.iter().sum();
        v.truncate(5);
        v.shrink_to_fit();
        // s1 = 3 * (39*40/2) = 2340; evens are i even (0,2..38 -> 20 terms): 6 * (19*20/2) = 1140
        s1 == 2340 && s2 == 1140 && v.len() == 5 && v[4] == 24
    };
    ok && live_bytes() == before
}

#[test_case]
fn alloc_vec_zst_and_empty() -> bool {
    use alloc::vec::Vec;
    let before = live_bytes();
    let ok = {
        let mut z: Vec<()> = Vec::new();
        for _ in 0..100 {
            z.push(());
        }
        let empty: Vec<u64> = Vec::new();
        z.len() == 100 && z.pop().is_some() && empty.is_empty() && live_bytes() == before
    };
    ok && live_bytes() == before
}

#[test_case]
fn alloc_vecdeque_ring_buffer() -> bool {
    use alloc::collections::VecDeque;
    let before = live_bytes();
    let ok = {
        let mut q = VecDeque::new();
        q.push_back(10u32);
        q.push_back(20);
        q.push_front(5);
        q.push_back(30);
        let a = q.pop_front();
        q.push_front(1);
        let b = q.pop_back();
        let sum: u32 = q.iter().sum();
        a == Some(5) && b == Some(30) && sum == 31 && q.len() == 3
    };
    ok && live_bytes() == before
}

#[test_case]
fn alloc_string_and_format() -> bool {
    use alloc::format;
    use alloc::string::String;
    let before = live_bytes();
    let ok = {
        let mut s = String::from("rust");
        s.push('-');
        s.push_str("auto");
        let f = format!("{s}:{:04x}", 0x2a);
        f == "rust-auto:002a" && f.len() == 14
    };
    ok && live_bytes() == before
}

#[test_case]
fn alloc_btreemap_crud_and_range() -> bool {
    use alloc::collections::BTreeMap;
    let before = live_bytes();
    let ok = {
        let mut m = BTreeMap::new();
        m.insert(30u32, 300u32);
        m.insert(10, 100);
        m.insert(20, 200);
        m.insert(40, 400);
        let prev = m.insert(20, 250);
        let range_sum: u32 = m.range(15..=35).map(|(_, &v)| v).sum();
        let removed = m.remove(&10);
        prev == Some(200)
            && range_sum == 550
            && removed == Some(100)
            && m.len() == 3
            && m.get(&40) == Some(&400)
    };
    ok && live_bytes() == before
}

#[test_case]
fn alloc_btreeset_set_ops() -> bool {
    use alloc::collections::BTreeSet;
    let before = live_bytes();
    let ok = {
        let mut a = BTreeSet::new();
        let mut b = BTreeSet::new();
        for x in [1u32, 2, 3, 4] {
            a.insert(x);
        }
        for x in [3u32, 4, 5, 6] {
            b.insert(x);
        }
        let inter_sum: u32 = a.intersection(&b).sum();
        let union_cnt = a.union(&b).count();
        let diff_sum: u32 = a.difference(&b).sum();
        inter_sum == 7 && union_cnt == 6 && diff_sum == 3
    };
    ok && live_bytes() == before
}

#[test_case]
fn alloc_binary_heap_priority() -> bool {
    use alloc::collections::BinaryHeap;
    let before = live_bytes();
    let ok = {
        let mut h = BinaryHeap::new();
        for x in [7u32, 2, 19, 1, 13, 5] {
            h.push(x);
        }
        let a = h.pop();
        let b = h.pop();
        let c = h.pop();
        a == Some(19) && b == Some(13) && c == Some(7) && h.peek() == Some(&5)
    };
    ok && live_bytes() == before
}

#[test_case]
fn alloc_rc_weak_refcount() -> bool {
    use alloc::rc::Rc;
    let before = live_bytes();
    let ok = {
        let r1 = Rc::new(123u32);
        let w = Rc::downgrade(&r1);
        let r2 = Rc::clone(&r1);
        let cnt1 = Rc::strong_count(&r1);
        let up1 = w.upgrade().map(|v| *v);
        drop(r2);
        drop(r1);
        let up2 = w.upgrade();
        cnt1 == 2 && up1 == Some(123) && up2.is_none()
    };
    ok && live_bytes() == before
}

#[test_case]
fn alloc_arc_atomic_refcount() -> bool {
    use alloc::sync::Arc;
    let before = live_bytes();
    let ok = {
        let a1 = Arc::new(987u32);
        let a2 = Arc::clone(&a1);
        let w = Arc::downgrade(&a1);
        let sc = Arc::strong_count(&a1);
        let wc = Arc::weak_count(&a1);
        let val = *a2;
        drop(a2);
        drop(a1);
        sc == 2 && wc == 1 && val == 987 && w.upgrade().is_none()
    };
    ok && live_bytes() == before
}

#[test_case]
fn alloc_overaligned_layouts() -> bool {
    use alloc::boxed::Box;
    #[repr(align(64))]
    struct Align64([u32; 4]);
    let before = live_bytes();
    let ok = {
        let b = Box::new(Align64([11, 22, 33, 44]));
        let addr = (&*b as *const Align64) as usize;
        let aligned = addr.is_multiple_of(64);
        let sum: u32 = b.0.iter().sum();
        aligned && sum == 110
    };
    ok && live_bytes() == before
}

#[test_case]
fn alloc_oom_try_reserve() -> bool {
    use alloc::vec::Vec;
    let before = live_bytes();
    let ok = {
        let mut v: Vec<u8> = Vec::new();
        let oom = v.try_reserve(1024 * 1024).is_err();
        let small_ok = v.try_reserve(16).is_ok();
        v.push(7);
        oom && small_ok && v[0] == 7
    };
    ok && live_bytes() == before
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> u32 {
    #[cfg(test)]
    test_main();
    harness::result_code()
}

#[cfg(not(any(target_arch = "tricore", target_arch = "rh850")))]
#[allow(dead_code)]
fn main() {
    let _ = rust_main();
}
