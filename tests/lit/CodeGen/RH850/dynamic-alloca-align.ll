; RUN: %llc -mtriple=rh850-unknown-none-eabi -mcpu=rh850g4mh -O2 -filetype=asm %s -o - | %FileCheck %s

declare void @use_ptr(ptr)

define void @dynamic_alloca_align32(i32 %n) {
; CHECK-LABEL: dynamic_alloca_align32:
; CHECK: movea -32, r0, [[MASK:r[0-9]+]]
; CHECK: and [[MASK]], [[SP:r[0-9]+]]
; CHECK: mov [[SP]], r3
  %p = alloca i8, i32 %n, align 32
  call void @use_ptr(ptr %p)
  ret void
}
