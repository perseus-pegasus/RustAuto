#![cfg_attr(any(target_arch = "tricore", target_arch = "rh850"), no_std)]
#![cfg_attr(any(target_arch = "tricore", target_arch = "rh850"), no_main)]

#[cfg(any(target_arch = "tricore", target_arch = "rh850"))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}

#[inline(always)]
fn fnv_mix(h: u32, v: u32) -> u32 {
    (h ^ v).wrapping_mul(16777619)
}

#[inline(always)]
fn fnv_mix64(h: u32, v: u64) -> u32 {
    fnv_mix(fnv_mix(h, v as u32), (v >> 32) as u32)
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct S1 {
    pub b: [u8; 1],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct S3 {
    pub b: [u8; 3],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct S5 {
    pub b: [u8; 5],
}
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct S5Packed {
    pub a: u8,
    pub b: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct S6 {
    pub h: [u16; 3],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct S7 {
    pub b: [u8; 7],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct S8 {
    pub lo: u32,
    pub hi: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct S9 {
    pub b: [u8; 9],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct S12 {
    pub w: [u32; 3],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct S16 {
    pub w: [u32; 4],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct S24 {
    pub w: [u32; 6],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct S32 {
    pub w: [u32; 8],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct OnePtr {
    pub p: *const i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TwoPtr {
    pub a: *const i32,
    pub b: *const i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PtrInt {
    pub p: *const i32,
    pub n: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IntPtr {
    pub n: i32,
    pub p: *const i32,
}

#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct Align8 {
    pub a: u8,
    pub b: u32,
}
#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub struct Align16 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

#[repr(u8)]
#[derive(Copy, Clone)]
pub enum EnumU8 {
    A = 1,
    B = 5,
    C = 200,
}

#[repr(i16)]
#[derive(Copy, Clone)]
pub enum EnumI16 {
    Neg = -12,
    Zero = 0,
    Pos = 300,
}

#[repr(u32)]
#[derive(Copy, Clone)]
pub enum EnumU32 {
    X = 0x1234,
    Y = 0x5678,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union Payload {
    pub u: u32,
    pub s: i32,
    pub f: f32,
    pub bytes: [u8; 4],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Tagged {
    pub tag: u8,
    pub val: Payload,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Nested {
    pub head: S8,
    pub mid: S5Packed,
    pub tail: Tagged,
}

unsafe extern "C" {
    fn c_echo_s1(x: S1) -> S1;
    fn c_echo_s3(x: S3) -> S3;
    fn c_echo_s5(x: S5) -> S5;
    fn c_echo_s5p(x: S5Packed) -> S5Packed;
    fn c_echo_s6(x: S6) -> S6;
    fn c_echo_s7(x: S7) -> S7;
    fn c_echo_s8(x: S8) -> S8;
    fn c_echo_s9(x: S9) -> S9;
    fn c_echo_s12(x: S12) -> S12;
    fn c_echo_s16(x: S16) -> S16;
    fn c_echo_s24(x: S24) -> S24;
    fn c_echo_s32(x: S32) -> S32;

    fn c_echo_oneptr(x: OnePtr) -> OnePtr;
    fn c_echo_twoptr(x: TwoPtr) -> TwoPtr;
    fn c_echo_ptrint(x: PtrInt) -> PtrInt;
    fn c_echo_intptr(x: IntPtr) -> IntPtr;

    fn c_echo_align8(x: Align8) -> Align8;
    fn c_echo_align16(x: Align16) -> Align16;

    fn c_ten_ints(
        a0: u32,
        a1: u32,
        a2: u32,
        a3: u32,
        a4: u32,
        a5: u32,
        a6: u32,
        a7: u32,
        a8: u32,
        a9: u32,
    ) -> u32;

    fn c_mixed_banks(
        p0: *const i32,
        d0: u32,
        p1: *const i32,
        d1: u32,
        p2: *const i32,
        d2: u32,
        p3: *const i32,
        d3: u32,
        p4: *const i32,
        d4: u32,
        p5: *const i32,
        d5: u32,
        p6: *const i32,
        p7: *const i32,
    ) -> u32;

    fn c_pair_backfill(a: u32, b: u64, c: u32, d: u64, e: u32) -> u64;
    fn c_mixed_fp(a: f32, p: *const i32, b: f64, k: u32, c: f32) -> f64;
    fn c_eval_nested(n: Nested, e1: u8, e2: i16, e3: u32) -> u32;
    fn c_trampoline(s: S8, big: S16, k: u64, p0: *const i32, p1: *const i32) -> u32;
    fn c_varargs_mixed(count: u32, ...) -> u32;
    fn c_nested_sret(a: S12, p: *const u32, b: S24, k: u64) -> S24;
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_cb_s8(x: S8, k: u64) -> S8 {
    S8 {
        lo: fnv_mix(x.lo, k as u32),
        hi: fnv_mix(x.hi, (k >> 32) as u32),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_cb_s16_u64(x: S16, y: u64, z: u32) -> u64 {
    let lo = x.w[0].wrapping_add(x.w[2]) ^ z;
    let hi = x.w[1] ^ x.w[3].wrapping_add(lo);
    (((hi as u64) << 32) | (lo as u64)).wrapping_add(y)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_c_calls_rust_all(
    p0: *const i32,
    p1: *const i32,
    c_fn: extern "C" fn(S8, u32) -> u32,
) -> u32 {
    // SAFETY: caller passes valid non-null pointers to i32 values.
    let v0 = unsafe { *p0 } as u32;
    // SAFETY: caller passes valid non-null pointers to i32 values.
    let v1 = unsafe { *p1 } as u32;
    let r1 = c_fn(S8 { lo: v0, hi: v1 }, 0x11);
    let r2 = c_fn(S8 { lo: r1, hi: v0 ^ v1 }, 0x22);
    fnv_mix(r1, r2)
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> u32 {
    let mut h: u32 = 0x811C_9DC5;

    // 1. Boundary struct sizes.
    // SAFETY: FFI calls to matching C ABI definitions in abi_torture_c.c.
    unsafe {
        let s1 = c_echo_s1(S1 { b: [7] });
        h = fnv_mix(h, s1.b[0] as u32);
        let s3 = c_echo_s3(S3 { b: [1, 2, 3] });
        for v in s3.b {
            h = fnv_mix(h, v as u32);
        }
        let s5 = c_echo_s5(S5 { b: [2, 4, 6, 8, 10] });
        for v in s5.b {
            h = fnv_mix(h, v as u32);
        }
        let s5p = c_echo_s5p(S5Packed {
            a: 0x3C,
            b: 0x1234_5678,
        });
        h = fnv_mix(h, s5p.a as u32);
        h = fnv_mix(h, core::ptr::addr_of!(s5p.b).read_unaligned());
        let s6 = c_echo_s6(S6 { h: [10, 20, 30] });
        for v in s6.h {
            h = fnv_mix(h, v as u32);
        }
        let s7 = c_echo_s7(S7 {
            b: [1, 3, 5, 7, 9, 11, 13],
        });
        for v in s7.b {
            h = fnv_mix(h, v as u32);
        }
        let s8 = c_echo_s8(S8 { lo: 42, hi: 0xAAAA });
        h = fnv_mix(h, s8.lo);
        h = fnv_mix(h, s8.hi);
        let s9 = c_echo_s9(S9 {
            b: [1, 2, 3, 4, 5, 6, 7, 8, 9],
        });
        for v in s9.b {
            h = fnv_mix(h, v as u32);
        }
        let s12 = c_echo_s12(S12 { w: [11, 22, 33] });
        for v in s12.w {
            h = fnv_mix(h, v);
        }
        let s16 = c_echo_s16(S16 {
            w: [100, 200, 300, 400],
        });
        for v in s16.w {
            h = fnv_mix(h, v);
        }
        let s24 = c_echo_s24(S24 {
            w: [1, 2, 3, 4, 5, 6],
        });
        for v in s24.w {
            h = fnv_mix(h, v);
        }
        let s32 = c_echo_s32(S32 {
            w: [10, 20, 30, 40, 50, 60, 70, 80],
        });
        for v in s32.w {
            h = fnv_mix(h, v);
        }

        // 2. Pointer/int <= 8B mixed structs (hash dereferenced values, never addresses).
        let vals: [i32; 8] = [13, -7, 29, 41, -55, 67, 89, 101];
        let op = c_echo_oneptr(OnePtr { p: &vals[0] });
        h = fnv_mix(h, *op.p as u32);
        let tp = c_echo_twoptr(TwoPtr {
            a: &vals[1],
            b: &vals[2],
        });
        h = fnv_mix(h, *tp.a as u32);
        h = fnv_mix(h, *tp.b as u32);
        let pi = c_echo_ptrint(PtrInt {
            p: &vals[3],
            n: 100,
        });
        h = fnv_mix(h, *pi.p as u32);
        h = fnv_mix(h, pi.n as u32);
        let ip = c_echo_intptr(IntPtr {
            n: 12,
            p: &vals[4],
        });
        h = fnv_mix(h, ip.n as u32);
        h = fnv_mix(h, *ip.p as u32);

        // 3. Aligned structs.
        let a8 = c_echo_align8(Align8 { a: 5, b: 0x2222 });
        h = fnv_mix(h, a8.a as u32);
        h = fnv_mix(h, a8.b);
        let a16 = c_echo_align16(Align16 {
            a: 10,
            b: 20,
            c: 30,
        });
        h = fnv_mix(h, a16.a);
        h = fnv_mix(h, a16.b);
        h = fnv_mix(h, a16.c);

        // 4. Register-bank exhaustion & stack spills.
        h = fnv_mix(h, c_ten_ints(1, 2, 3, 4, 5, 6, 7, 8, 9, 10));
        h = fnv_mix(
            h,
            c_mixed_banks(
                &vals[0], 11, &vals[1], 22, &vals[2], 33, &vals[3], 44, &vals[4], 55, &vals[5], 66,
                &vals[6], &vals[7],
            ),
        );

        // 5. 64-bit even-pair alignment & d5 backfill.
        let pb = c_pair_backfill(
            0x11,
            0x0123_4567_89AB_CDEF,
            0x22,
            0xFEDC_BA98_7654_3210,
            0x33,
        );
        h = fnv_mix64(h, pb);

        // 6. Mixed exact dyadic f32/f64/ptr/int.
        let fp = c_mixed_fp(2.5, &vals[2], 1.25, 9, 0.5);
        h = fnv_mix(h, (fp * 4.0) as i32 as u32);

        // 7. Nested struct, tagged union, enums.
        let n0 = Nested {
            head: S8 { lo: 3, hi: 9 },
            mid: S5Packed { a: 4, b: 0xABCD },
            tail: Tagged {
                tag: 0,
                val: Payload { u: 0x5555 },
            },
        };
        let n1 = Nested {
            head: S8 { lo: 7, hi: 11 },
            mid: S5Packed { a: 8, b: 0x1234 },
            tail: Tagged {
                tag: 1,
                val: Payload { f: 12.5 },
            },
        };
        h = fnv_mix(
            h,
            c_eval_nested(n0, EnumU8::C as u8, EnumI16::Neg as i16, EnumU32::X as u32),
        );
        h = fnv_mix(
            h,
            c_eval_nested(n1, EnumU8::B as u8, EnumI16::Pos as i16, EnumU32::Y as u32),
        );

        // 8. Bidirectional callback trampolines.
        h = fnv_mix(
            h,
            c_trampoline(
                S8 { lo: 5, hi: 8 },
                S16 { w: [1, 2, 3, 4] },
                0x0011_2233_4455_6677,
                &vals[0],
                &vals[5],
            ),
        );

        // 9. Mixed-type varargs + va_copy.
        let p_var: *const i32 = &vals[6];
        h = fnv_mix(
            h,
            c_varargs_mixed(4u32, 0xCAFEu32, 0x0102_0304_0506_0708u64, 15.5f64, p_var),
        );

        // 10. Nested sret (S24) with multiple struct & ptr args.
        let uv: u32 = 0x77;
        let ns = c_nested_sret(s12, &uv, s24, 0x00AA_00BB_00CC_00DD);
        for v in ns.w {
            h = fnv_mix(h, v);
        }
    }

    h
}

#[cfg(not(any(target_arch = "tricore", target_arch = "rh850")))]
fn main() {
    println!("{:08x}", rust_main());
}
