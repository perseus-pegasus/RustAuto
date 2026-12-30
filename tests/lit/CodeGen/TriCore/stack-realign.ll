; RUN: %llc -mtriple=tricore-unknown-none-eabi -mcpu=tc37x -O2 -filetype=asm %s -o - | %FileCheck %s
; RUN: %llc -mtriple=tricore-unknown-none-eabi -mcpu=tc49x -O2 -filetype=asm %s -o - | %FileCheck %s

declare void @use_ptr(ptr)

; CHECK-LABEL: realign_64:
; CHECK: mov.aa a14, a10
; CHECK: mov.d d0, a10
; CHECK: sh d0, -6
; CHECK: sh d0, 6
; CHECK: mov.a a10, d0
define i32 @realign_64(i32 %x) {
entry:
  %buf = alloca [4 x i32], align 64
  store volatile i32 %x, ptr %buf, align 64
  call void @use_ptr(ptr %buf)
  %r = load volatile i32, ptr %buf, align 64
  ret i32 %r
}

; CHECK-LABEL: realign_16_with_stack_arg:
; CHECK: mov.aa a14, a10
; CHECK: mov.d d0, a10
; CHECK: sh d0, -4
; CHECK: sh d0, 4
; CHECK: mov.a a10, d0
; CHECK: ld.w {{d[0-9]+}}, [a14]
; CHECK: lea {{a[0-9]+}}, [a10]
define i32 @realign_16_with_stack_arg(i32 %a0, i32 %a1, i32 %a2, i32 %a3, i32 %s4) {
entry:
  %buf = alloca [4 x i32], align 16
  store volatile i32 %s4, ptr %buf, align 16
  call void @use_ptr(ptr %buf)
  %r = load volatile i32, ptr %buf, align 16
  ret i32 %r
}

; CHECK-LABEL: no_realign_8:
; CHECK-NOT: mov.aa a14, a10
; CHECK-NOT: sh d0,
define i32 @no_realign_8(i32 %x) {
entry:
  %buf = alloca [4 x i32], align 8
  store volatile i32 %x, ptr %buf, align 8
  call void @use_ptr(ptr %buf)
  %r = load volatile i32, ptr %buf, align 8
  ret i32 %r
}
