; RUN: %llc -mtriple=rh850-unknown-none-eabi -mcpu=rh850g4mh -O2 -verify-machineinstrs -filetype=asm %s -o - | %FileCheck %s

; Under minsize/optsize (-Oz), cross-positioned commutative add i64 operands
; across a 2-entry diamond should fold into a single add/adf + jmp [r31].
; CHECK-LABEL: oz_option_add_i64:
; CHECK: adf
; CHECK-NOT: adf
; CHECK: jmp [r31]
; CHECK-NOT: jmp [r31]
define i64 @oz_option_add_i64(ptr readonly align 4 dereferenceable(12) %opt, i64 %fallback) minsize optsize {
entry:
  %tag = load i32, ptr %opt, align 4
  %cond = trunc i32 %tag to i1
  br i1 %cond, label %then, label %else

then:
  %ptr = getelementptr inbounds i8, ptr %opt, i32 4
  %v = load i64, ptr %ptr, align 4
  %m = mul i64 %v, 3
  %a = add i64 %m, %fallback
  br label %merge

else:
  %b = add i64 %fallback, -7
  br label %merge

merge:
  %res = phi i64 [ %a, %then ], [ %b, %else ]
  ret i64 %res
}
