; RUN: %llc -mtriple=rh850-unknown-none-eabi -mcpu=rh850g4mh -O2 -filetype=asm %s -o - | %FileCheck %s

declare void @use_ptr(ptr)

; CHECK-LABEL: realign_16_with_stack_arg:
; CHECK: prepare {{{.*}}r29{{.*}}},
; CHECK: mov r3, r29
; CHECK: shr 4, r3
; CHECK: shl 4, r3
; CHECK: ld.w {{[0-9]+}}[r29],
; CHECK: {{movea [0-9]+, r3, r6|mov r3, r6}}
; CHECK: mov r29, r3
; CHECK: dispose
define i32 @realign_16_with_stack_arg(i32 %a0, i32 %a1, i32 %a2, i32 %a3, i32 %a4) {
entry:
  %buf = alloca [4 x i32], align 16
  store volatile i32 %a4, ptr %buf, align 16
  call void @use_ptr(ptr %buf)
  %v = load volatile i32, ptr %buf, align 16
  ret i32 %v
}

; CHECK-LABEL: realign_64:
; CHECK: mov r3, r29
; CHECK: shr 6, r3
; CHECK: shl 6, r3
; CHECK: mov r29, r3
define void @realign_64(i32 %x) {
entry:
  %buf = alloca [16 x i32], align 64
  store volatile i32 %x, ptr %buf, align 64
  call void @use_ptr(ptr %buf)
  ret void
}

; CHECK-LABEL: realign_16_vla:
; CHECK: prepare {{{.*}}r28{{.*}}r29{{.*}}},
; CHECK: mov r3, r29
; CHECK: shr 4, r3
; CHECK: shl 4, r3
; CHECK: mov r3, r28
; CHECK: {{movea [0-9]+, r28,|mov r28, r6}}
; CHECK: mov r29, r3
; CHECK: dispose
define void @realign_16_vla(i32 %n) {
entry:
  %fixed = alloca [4 x i32], align 16
  %dyn = alloca i8, i32 %n, align 4
  store volatile i32 %n, ptr %fixed, align 16
  call void @use_ptr(ptr %fixed)
  call void @use_ptr(ptr %dyn)
  ret void
}

; CHECK-LABEL: no_realign_4:
; CHECK-NOT: shr {{[0-9]+}}, r3
; CHECK-NOT: shl {{[0-9]+}}, r3
; CHECK: dispose 1, {lp}, [lp]
define void @no_realign_4(i32 %x) {
entry:
  %buf = alloca i32, align 4
  store volatile i32 %x, ptr %buf, align 4
  call void @use_ptr(ptr %buf)
  ret void
}
