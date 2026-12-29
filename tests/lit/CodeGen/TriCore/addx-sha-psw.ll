; RUN: %llc -mtriple=tricore-unknown-none-eabi -mcpu=tc37x -O2 -filetype=asm %s -o - | %FileCheck %s
; RUN: %llc -mtriple=tricore-unknown-none-eabi -mcpu=tc49x -O2 -filetype=asm %s -o - | %FileCheck %s

; TriCore SHA unconditionally updates PSW.C (set to 1 if any shifted-out bit is
; non-zero). Verify LLVM never schedules `sha` between `addx`/`addc` or
; `subx`/`subc` when lowering 64-bit arithmetic with a sign-extended 32-bit
; operand (the `runtime/c/src/time.c:mktime` regression pattern).

define i64 @add_sext_i32_to_i64(i64 %days, i32 %mday) {
; CHECK-LABEL: add_sext_i32_to_i64:
; CHECK:       addx
; CHECK-NOT:   sha
; CHECK:       addc
  %sub = add i32 %mday, -1
  %ext = sext i32 %sub to i64
  %res = add i64 %days, %ext
  ret i64 %res
}

define i64 @sub_sext_i32_to_i64(i64 %days, i32 %mday) {
; CHECK-LABEL: sub_sext_i32_to_i64:
; CHECK:       subx
; CHECK-NOT:   sha
; CHECK:       subc
  %sub = add i32 %mday, -1
  %ext = sext i32 %sub to i64
  %res = sub i64 %days, %ext
  ret i64 %res
}
