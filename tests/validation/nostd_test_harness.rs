#![allow(dead_code)]

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

#[cfg(any(target_arch = "tricore", target_arch = "rh850"))]
const POOL_SIZE: usize = 12 * 1024;
#[cfg(not(any(target_arch = "tricore", target_arch = "rh850")))]
const POOL_SIZE: usize = 64 * 1024;

const HDR_ALIGN: usize = 8;
const MAX_ALIGN: usize = 64;

#[repr(C)]
struct BlockHdr {
    block_size: usize,
    used: usize,
    req_size: usize,
    _pad: usize,
}

const HDR_SIZE: usize = core::mem::size_of::<BlockHdr>();
const USIZE_SIZE: usize = core::mem::size_of::<usize>();

#[repr(C, align(64))]
struct AlignedPool(UnsafeCell<[u8; POOL_SIZE]>);

// SAFETY: Access to the backing byte array is serialized by `FreeListAlloc::lock`.
unsafe impl Sync for AlignedPool {}

pub struct FreeListAlloc {
    lock: AtomicBool,
    inited: AtomicBool,
    live: AtomicUsize,
    pool: AlignedPool,
}

impl FreeListAlloc {
    pub const fn new() -> Self {
        Self {
            lock: AtomicBool::new(false),
            inited: AtomicBool::new(false),
            live: AtomicUsize::new(0),
            pool: AlignedPool(UnsafeCell::new([0u8; POOL_SIZE])),
        }
    }

    #[inline]
    fn acquire(&self) {
        while self
            .lock
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            core::hint::spin_loop();
        }
    }

    #[inline]
    fn release(&self) {
        self.lock.store(false, Ordering::Release);
    }

    #[inline]
    fn align_up(val: usize, align: usize) -> Option<usize> {
        let mask = align.checked_sub(1)?;
        val.checked_add(mask).map(|v| v & !mask)
    }

    fn base_ptr(&self) -> *mut u8 {
        self.pool.0.get().cast::<u8>()
    }

    unsafe fn hdr_at(&self, off: usize) -> *mut BlockHdr {
        // SAFETY: callers guarantee `off` is HDR_ALIGN-aligned and within POOL_SIZE - HDR_SIZE.
        unsafe { self.base_ptr().add(off).cast::<BlockHdr>() }
    }

    fn ensure_init(&self) {
        if !self.inited.load(Ordering::Relaxed) {
            // SAFETY: pool is at least HDR_SIZE bytes and lock is held.
            unsafe {
                let hdr = self.hdr_at(0);
                (*hdr).block_size = POOL_SIZE;
                (*hdr).used = 0;
                (*hdr).req_size = 0;
                (*hdr)._pad = 0;
            }
            self.inited.store(true, Ordering::Relaxed);
        }
    }

    fn coalesce(&self) {
        let mut off = 0usize;
        while off + HDR_SIZE <= POOL_SIZE {
            // SAFETY: lock is held and `off` walks valid block headers inside the pool.
            unsafe {
                let cur = self.hdr_at(off);
                let cur_size = (*cur).block_size;
                if cur_size < HDR_SIZE || off.saturating_add(cur_size) > POOL_SIZE {
                    break;
                }
                if (*cur).used == 0 {
                    let mut next_off = off + cur_size;
                    let mut merged = cur_size;
                    while next_off + HDR_SIZE <= POOL_SIZE {
                        let nxt = self.hdr_at(next_off);
                        let nxt_size = (*nxt).block_size;
                        if nxt_size < HDR_SIZE
                            || next_off.saturating_add(nxt_size) > POOL_SIZE
                            || (*nxt).used != 0
                        {
                            break;
                        }
                        merged += nxt_size;
                        next_off += nxt_size;
                    }
                    (*cur).block_size = merged;
                    off += merged;
                } else {
                    off += cur_size;
                }
            }
        }
    }

    pub fn live_bytes(&self) -> usize {
        self.live.load(Ordering::SeqCst)
    }
}

impl Default for FreeListAlloc {
    fn default() -> Self {
        Self::new()
    }
}

// SAFETY: `acquire`/`release` serialize all pool metadata mutations; returned pointers stay
// valid and uniquely owned within `self.pool` until `dealloc`.
unsafe impl GlobalAlloc for FreeListAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let req_size = layout.size();
        let req_align = layout.align();
        if req_size == 0 {
            return ptr::without_provenance_mut(req_align);
        }
        if !req_align.is_power_of_two() || req_align > MAX_ALIGN || req_size > POOL_SIZE {
            return ptr::null_mut();
        }

        self.acquire();
        self.ensure_init();

        let eff_align = req_align.max(USIZE_SIZE);
        let base_addr = self.base_ptr() as usize;
        let mut off = 0usize;
        let mut result = ptr::null_mut();

        while off + HDR_SIZE <= POOL_SIZE {
            // SAFETY: lock is held and `off` walks valid block headers inside the pool.
            unsafe {
                let hdr = self.hdr_at(off);
                let blk_size = (*hdr).block_size;
                if blk_size < HDR_SIZE || off.saturating_add(blk_size) > POOL_SIZE {
                    break;
                }
                if (*hdr).used == 0 {
                    let min_user = match base_addr
                        .checked_add(off)
                        .and_then(|v| v.checked_add(HDR_SIZE + USIZE_SIZE))
                    {
                        Some(v) => v,
                        None => break,
                    };
                    let user_addr = match Self::align_up(min_user, eff_align) {
                        Some(v) => v,
                        None => break,
                    };
                    let user_end = match user_addr.checked_add(req_size) {
                        Some(v) => v,
                        None => break,
                    };
                    let rel_end = match user_end.checked_sub(base_addr) {
                        Some(v) => v,
                        None => break,
                    };
                    let needed_end = match Self::align_up(rel_end, HDR_ALIGN) {
                        Some(v) => v,
                        None => break,
                    };
                    let blk_end = off + blk_size;
                    if needed_end <= blk_end {
                        let needed = needed_end - off;
                        let remain = blk_size - needed;
                        if remain >= HDR_SIZE + HDR_ALIGN {
                            let tail = self.hdr_at(needed_end);
                            (*tail).block_size = remain;
                            (*tail).used = 0;
                            (*tail).req_size = 0;
                            (*tail)._pad = 0;
                            (*hdr).block_size = needed;
                        }
                        (*hdr).used = 1;
                        (*hdr).req_size = req_size;

                        let user_off = user_addr - base_addr;
                        let user_ptr = self.base_ptr().add(user_off);
                        let back_ptr = user_ptr.sub(USIZE_SIZE).cast::<usize>();
                        ptr::write(back_ptr, off);
                        self.live.fetch_add(req_size, Ordering::SeqCst);
                        result = user_ptr;
                        break;
                    }
                }
                off += blk_size;
            }
        }

        self.release();
        result
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let req_size = layout.size();
        if req_size == 0 || ptr.is_null() {
            return;
        }
        self.acquire();
        // SAFETY: `ptr` was returned by `alloc`, so `ptr - USIZE_SIZE` holds its valid block offset.
        unsafe {
            let blk_off = ptr::read(ptr.sub(USIZE_SIZE).cast::<usize>());
            if blk_off + HDR_SIZE <= POOL_SIZE {
                let hdr = self.hdr_at(blk_off);
                if (*hdr).used != 0 {
                    (*hdr).used = 0;
                    (*hdr).req_size = 0;
                    self.live.fetch_sub(req_size, Ordering::SeqCst);
                    self.coalesce();
                }
            }
        }
        self.release();
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if new_size == 0 {
            // SAFETY: forwarding dealloc contract from caller.
            unsafe { self.dealloc(ptr, layout) };
            return ptr::without_provenance_mut(layout.align());
        }
        let new_layout = match Layout::from_size_align(new_size, layout.align()) {
            Ok(l) => l,
            Err(_) => return ptr::null_mut(),
        };
        // SAFETY: forwarding alloc contract.
        let new_ptr = unsafe { self.alloc(new_layout) };
        if new_ptr.is_null() {
            return ptr::null_mut();
        }
        if !ptr.is_null() && layout.size() > 0 {
            let copy_len = layout.size().min(new_size);
            // SAFETY: `ptr` and `new_ptr` are non-overlapping valid allocations of at least `copy_len`.
            unsafe { ptr::copy_nonoverlapping(ptr, new_ptr, copy_len) };
            // SAFETY: `ptr` was previously allocated with `layout`.
            unsafe { self.dealloc(ptr, layout) };
        }
        new_ptr
    }
}

pub trait Testable {
    fn run(&self) -> bool;
    fn name(&self) -> &'static str;
}

impl<T: Fn() -> bool> Testable for T {
    fn run(&self) -> bool {
        self()
    }

    fn name(&self) -> &'static str {
        core::any::type_name::<T>()
    }
}

static RESULT_CODE: AtomicU32 = AtomicU32::new(0);

pub fn run_tests(tests: &[&dyn Testable]) {
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut first_fail_idx = 0usize;

    for (idx, t) in tests.iter().enumerate() {
        let ok = t.run();
        #[cfg(not(any(target_arch = "tricore", target_arch = "rh850")))]
        {
            if ok {
                println!("[PASS] {}", t.name());
            } else {
                println!("[FAIL] {}", t.name());
            }
        }
        if ok {
            passed += 1;
        } else {
            if failed == 0 {
                first_fail_idx = idx;
            }
            failed += 1;
        }
    }

    let total = passed + failed;
    let code = if failed == 0 && total > 0 {
        0xA000_0000u32 | (total as u32 & 0xFFFF)
    } else {
        0xE000_0000u32 | ((first_fail_idx as u32 & 0x0FFF) << 16) | (failed as u32 & 0xFFFF)
    };
    RESULT_CODE.store(code, Ordering::SeqCst);

    #[cfg(not(any(target_arch = "tricore", target_arch = "rh850")))]
    {
        println!("RESULT=0x{code:08x}");
        if failed > 0 {
            std::process::exit(1);
        }
    }
}

pub fn result_code() -> u32 {
    RESULT_CODE.load(Ordering::SeqCst)
}
