; RUN: %llc -mtriple=tricore-unknown-none-eabi -mcpu=tc37x -O2 -verify-machineinstrs -filetype=asm %s -o - | %FileCheck %s

declare i64 @sink_six_i64(i64, i64, i64, i64, i64, i64)

; Verify passing > 4 i64 arguments (exceeding TriCore e4/e6 register-pair slots)
; spills the trailing arguments onto the stack and returns the i64 result.
; CHECK-LABEL: caller_six_i64:
; CHECK: st.w
; CHECK: call sink_six_i64
; CHECK: ret
define i64 @caller_six_i64(i64 %a, i64 %b) {
entry:
  %c = add i64 %a, 1
  %d = add i64 %b, 2
  %e = add i64 %a, 3
  %f = add i64 %b, 4
  %r = call i64 @sink_six_i64(i64 %a, i64 %b, i64 %c, i64 %d, i64 %e, i64 %f)
  ret i64 %r
}

; CHECK-LABEL: sum_six_i64:
; CHECK: ld.w
; CHECK: ret
define i64 @sum_six_i64(i64 %a, i64 %b, i64 %c, i64 %d, i64 %e, i64 %f) {
entry:
  %s1 = add i64 %a, %b
  %s2 = add i64 %s1, %c
  %s3 = add i64 %s2, %d
  %s4 = add i64 %s3, %e
  %s5 = add i64 %s4, %f
  ret i64 %s5
}
