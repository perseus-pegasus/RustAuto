; RUN: %llc -mtriple=rh850-unknown-none-eabi -mcpu=rh850g4mh -O2 -filetype=asm %s -o - | %FileCheck %s

declare i32 @helper(i32)

; CHECK-LABEL: sum_across_calls:
; CHECK: prepare
; CHECK: {{mov r[0-9]+, r10|add r[0-9]+, r10}}
; CHECK: dispose {{.*}}, [lp]
define i32 @sum_across_calls(i32 %a, i32 %b, i32 %c) {
entry:
  %r0 = call i32 @helper(i32 %a)
  %r1 = call i32 @helper(i32 %b)
  %r2 = call i32 @helper(i32 %c)
  %r3 = call i32 @helper(i32 %r0)
  %s0 = add i32 %r0, %r1
  %s1 = add i32 %s0, %r2
  %s2 = add i32 %s1, %r3
  ret i32 %s2
}
