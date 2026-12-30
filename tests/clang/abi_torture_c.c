#include <stdarg.h>
#include <stdint.h>
#include <string.h>

static uint32_t fnv_mix(uint32_t h, uint32_t v) { return (h ^ v) * 16777619u; }
static uint32_t fnv_mix64(uint32_t h, uint64_t v) {
  h = fnv_mix(h, (uint32_t)(v & 0xFFFFFFFFu));
  return fnv_mix(h, (uint32_t)(v >> 32));
}

/* 1. Boundary struct sizes: 1, 3, 5, 5p, 6, 7, 8, 9, 12, 16, 24, 32 */
typedef struct { uint8_t b[1]; } S1;
typedef struct { uint8_t b[3]; } S3;
typedef struct { uint8_t b[5]; } S5;
typedef struct __attribute__((packed)) { uint8_t a; uint32_t b; } S5Packed;
typedef struct { uint16_t h[3]; } S6;
typedef struct { uint8_t b[7]; } S7;
typedef struct { uint32_t lo; uint32_t hi; } S8;
typedef struct { uint8_t b[9]; } S9;
typedef struct { uint32_t w[3]; } S12;
typedef struct { uint32_t w[4]; } S16;
typedef struct { uint32_t w[6]; } S24;
typedef struct { uint32_t w[8]; } S32;

/* 2. Pointer/int <= 8B mixed structs */
typedef struct { const int32_t *p; } OnePtr;
typedef struct { const int32_t *a; const int32_t *b; } TwoPtr;
typedef struct { const int32_t *p; int32_t n; } PtrInt;
typedef struct { int32_t n; const int32_t *p; } IntPtr;

/* 3. Aligned structs */
typedef struct { _Alignas(8) uint8_t a; uint32_t b; } Align8;
typedef struct { _Alignas(16) uint32_t a; uint32_t b; uint32_t c; } Align16;

/* 7. Nested struct, tagged union, enums */
typedef enum { EU_A = 1, EU_B = 5, EU_C = 200 } EnumU8;
typedef enum { EI_NEG = -12, EI_ZERO = 0, EI_POS = 300 } EnumI16;
typedef enum { E32_X = 0x1234u, E32_Y = 0x5678u } EnumU32;

typedef union {
  uint32_t u;
  int32_t s;
  float f;
  uint8_t bytes[4];
} Payload;

typedef struct {
  uint8_t tag;
  Payload val;
} Tagged;

typedef struct {
  S8 head;
  S5Packed mid;
  Tagged tail;
} Nested;

/* Rust-provided callbacks for bidirectional verification */
extern S8 rust_cb_s8(S8 x, uint64_t k);
extern uint64_t rust_cb_s16_u64(S16 x, uint64_t y, uint32_t z);
extern uint32_t rust_c_calls_rust_all(const int32_t *p0, const int32_t *p1,
                                      uint32_t (*c_fn)(S8, uint32_t));

/* 1. Boundary sizes C functions */
S1 c_echo_s1(S1 x) { x.b[0] = (uint8_t)(x.b[0] + 3u); return x; }
S3 c_echo_s3(S3 x) { x.b[0] ^= 0x55u; x.b[2] = (uint8_t)(x.b[2] + x.b[1]); return x; }
S5 c_echo_s5(S5 x) { x.b[4] = (uint8_t)(x.b[0] + x.b[4]); return x; }
S5Packed c_echo_s5p(S5Packed x) {
  uint32_t b;
  memcpy(&b, &x.b, sizeof(b));
  b = b + x.a + 0x11223344u;
  memcpy(&x.b, &b, sizeof(b));
  x.a = (uint8_t)(x.a ^ 0xA5u);
  return x;
}
S6 c_echo_s6(S6 x) { x.h[0] += 7u; x.h[2] ^= x.h[1]; return x; }
S7 c_echo_s7(S7 x) { x.b[6] = (uint8_t)(x.b[0] + x.b[3] + x.b[6]); return x; }
S8 c_echo_s8(S8 x) { S8 r = {x.lo + 11u, x.hi ^ 0x00FF00FFu}; return r; }
S9 c_echo_s9(S9 x) { x.b[8] = (uint8_t)(x.b[0] ^ x.b[4] ^ x.b[8]); return x; }
S12 c_echo_s12(S12 x) { x.w[0] += x.w[2]; x.w[1] ^= 0x13579BDFu; return x; }
S16 c_echo_s16(S16 x) {
  x.w[0] += x.w[3];
  x.w[2] ^= x.w[1];
  return x;
}
S24 c_echo_s24(S24 x) {
  for (int i = 0; i < 6; ++i) x.w[i] = fnv_mix(x.w[i], (uint32_t)i + 1u);
  return x;
}
S32 c_echo_s32(S32 x) {
  for (int i = 0; i < 8; ++i) x.w[i] = x.w[i] ^ (0x9E3779B9u + (uint32_t)i);
  return x;
}

/* 2. Pointer/int <= 8B mixed structs */
OnePtr c_echo_oneptr(OnePtr x) { return x; }
TwoPtr c_echo_twoptr(TwoPtr x) { TwoPtr r = {x.b, x.a}; return r; }
PtrInt c_echo_ptrint(PtrInt x) { PtrInt r = {x.p, x.n + 5}; return r; }
IntPtr c_echo_intptr(IntPtr x) { IntPtr r = {x.n * 3, x.p}; return r; }

/* 3. Aligned structs */
Align8 c_echo_align8(Align8 x) { x.a = (uint8_t)(x.a + 9u); x.b ^= 0x5A5Au; return x; }
Align16 c_echo_align16(Align16 x) { x.a += 1u; x.b += x.c; x.c ^= 0x7777u; return x; }

/* 4. Register-bank exhaustion & stack spills */
uint32_t c_ten_ints(uint32_t a0, uint32_t a1, uint32_t a2, uint32_t a3, uint32_t a4,
                    uint32_t a5, uint32_t a6, uint32_t a7, uint32_t a8, uint32_t a9) {
  uint32_t h = 0x811C9DC5u;
  uint32_t vals[10] = {a0, a1, a2, a3, a4, a5, a6, a7, a8, a9};
  for (int i = 0; i < 10; ++i) h = fnv_mix(h, vals[i] + (uint32_t)i);
  return h;
}

uint32_t c_mixed_banks(const int32_t *p0, uint32_t d0, const int32_t *p1, uint32_t d1,
                       const int32_t *p2, uint32_t d2, const int32_t *p3, uint32_t d3,
                       const int32_t *p4, uint32_t d4, const int32_t *p5, uint32_t d5,
                       const int32_t *p6, const int32_t *p7) {
  uint32_t h = 0x811C9DC5u;
  const int32_t *ps[8] = {p0, p1, p2, p3, p4, p5, p6, p7};
  uint32_t ds[6] = {d0, d1, d2, d3, d4, d5};
  for (int i = 0; i < 8; ++i) h = fnv_mix(h, (uint32_t)(ps[i] ? *ps[i] : -1));
  for (int i = 0; i < 6; ++i) h = fnv_mix(h, ds[i]);
  return h;
}

/* 5. 64-bit even-pair alignment & d5 backfill */
uint64_t c_pair_backfill(uint32_t a, uint64_t b, uint32_t c, uint64_t d, uint32_t e) {
  return (b + d) ^ (((uint64_t)a << 32) | c) ^ ((uint64_t)e * 0x10001ULL);
}

/* 6. Mixed f32/f64/ptr/int (exact dyadic floats) */
double c_mixed_fp(float a, const int32_t *p, double b, uint32_t k, float c) {
  double v = (double)a + b + (double)c + (double)(p ? *p : 0) + (double)(k & 15u) * 0.25;
  return v;
}

/* 7. Nested struct, tagged union, enums */
uint32_t c_eval_nested(Nested n, uint8_t e1, int16_t e2, uint32_t e3) {
  uint32_t h = 0x811C9DC5u;
  uint32_t mb;
  memcpy(&mb, &n.mid.b, sizeof(mb));
  h = fnv_mix(h, n.head.lo);
  h = fnv_mix(h, n.head.hi);
  h = fnv_mix(h, n.mid.a);
  h = fnv_mix(h, mb);
  h = fnv_mix(h, n.tail.tag);
  if (n.tail.tag == 0) {
    h = fnv_mix(h, n.tail.val.u);
  } else if (n.tail.tag == 1) {
    h = fnv_mix(h, (uint32_t)(int32_t)n.tail.val.f);
  } else {
    h = fnv_mix(h, (uint32_t)n.tail.val.s);
  }
  h = fnv_mix(h, e1);
  h = fnv_mix(h, (uint32_t)(int32_t)e2);
  h = fnv_mix(h, e3);
  return h;
}

/* 8. Callback trampolines */
static uint32_t c_local_cb(S8 s, uint32_t k) {
  return fnv_mix(s.lo ^ k, s.hi);
}

uint32_t c_trampoline(S8 s, S16 big, uint64_t k, const int32_t *p0, const int32_t *p1) {
  S8 r1 = rust_cb_s8(s, k);
  uint64_t r2 = rust_cb_s16_u64(big, k ^ 0x55AAULL, r1.lo);
  uint32_t r3 = rust_c_calls_rust_all(p0, p1, c_local_cb);
  uint32_t h = fnv_mix(r1.lo, r1.hi);
  h = fnv_mix64(h, r2);
  return fnv_mix(h, r3);
}

/* 9. Mixed-type varargs + va_copy */
uint32_t c_varargs_mixed(uint32_t count, ...) {
  va_list ap;
  va_list ap2;
  va_start(ap, count);
  va_copy(ap2, ap);

  uint32_t h1 = 0x811C9DC5u;
  uint32_t a = va_arg(ap, uint32_t);
  uint64_t b = va_arg(ap, uint64_t);
  double c = va_arg(ap, double);
  const int32_t *p = va_arg(ap, const int32_t *);
  h1 = fnv_mix(h1, count);
  h1 = fnv_mix(h1, a);
  h1 = fnv_mix64(h1, b);
  h1 = fnv_mix(h1, (uint32_t)(int32_t)c);
  h1 = fnv_mix(h1, (uint32_t)(p ? *p : 0));

  uint32_t h2 = 0x811C9DC5u;
  uint32_t a2 = va_arg(ap2, uint32_t);
  uint64_t b2 = va_arg(ap2, uint64_t);
  double c2 = va_arg(ap2, double);
  const int32_t *p2 = va_arg(ap2, const int32_t *);
  h2 = fnv_mix(h2, count);
  h2 = fnv_mix(h2, a2);
  h2 = fnv_mix64(h2, b2);
  h2 = fnv_mix(h2, (uint32_t)(int32_t)c2);
  h2 = fnv_mix(h2, (uint32_t)(p2 ? *p2 : 0));

  va_end(ap2);
  va_end(ap);
  return (h1 == h2) ? h1 : (h1 ^ 0xDEAD0001u);
}

/* 10. Nested sret (S24) with multiple struct & ptr args */
S24 c_nested_sret(S12 a, const uint32_t *p, S24 b, uint64_t k) {
  S24 out;
  uint32_t pv = p ? *p : 0u;
  out.w[0] = a.w[0] + b.w[0] + pv;
  out.w[1] = a.w[1] ^ b.w[1] ^ (uint32_t)(k & 0xFFFFFFFFu);
  out.w[2] = a.w[2] + b.w[2] + (uint32_t)(k >> 32);
  out.w[3] = fnv_mix(b.w[3], a.w[0]);
  out.w[4] = fnv_mix(b.w[4], pv);
  out.w[5] = out.w[0] ^ out.w[1] ^ out.w[2] ^ out.w[3] ^ out.w[4] ^ b.w[5];
  return out;
}
