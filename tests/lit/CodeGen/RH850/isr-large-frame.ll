; RUN: %llc -mtriple=rh850-unknown-none-eabi -mcpu=rh850g4mh -mattr=+fpu -O2 -filetype=asm %s -o - | %FileCheck %s

declare void @helper_callee(ptr)

; A non-banked EI interrupt handler with a >= 32,768-byte frame must adjust SP
; without clobbering restored r1 in the epilogue before eiret.
define void @large_frame_ei_isr() "interrupt"="ei" {
; CHECK-LABEL: large_frame_ei_isr:
; CHECK: addi -32768, r3, r3
; CHECK: addi -{{[0-9]+}}, r3, r3
; CHECK: addi 32764, r3, r3
; CHECK-NOT: mov {{[0-9]+}}, r1
; CHECK: eiret
  %buf = alloca [40000 x i8], align 4
  call void @helper_callee(ptr %buf)
  ret void
}
