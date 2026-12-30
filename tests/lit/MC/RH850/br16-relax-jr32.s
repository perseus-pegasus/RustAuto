# RUN: %llvm-mc -triple=rh850-unknown-none-eabi -mcpu=rh850g4mh -filetype=obj %s -o %t.o
# RUN: %llvm-objdump -d --mcpu=rh850g4mh %t.o | %FileCheck %s

  .text
  .globl _start
_start:
  br .Lfar
  .space 300, 0
.Lfar:
  jmp [r31]

# CHECK-LABEL: <_start>:
# CHECK: jr 304
# CHECK-NOT: e5 07
# CHECK-NOT: f5 07
