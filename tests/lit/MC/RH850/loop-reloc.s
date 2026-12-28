# RUN: %llvm-mc -triple=rh850-unknown-none-eabi -mcpu=rh850g4mh -filetype=obj %s -o %t.o
# RUN: %llvm-objdump -dr --mcpu=rh850g4mh %t.o | %FileCheck %s --check-prefix=RELOC
# RUN: %lld -flavor gnu -Ttext=0x10008 --defsym=ext_loop_target=0x10000 %t.o -o %t.elf
# RUN: %llvm-objdump -d --mcpu=rh850g4mh %t.elf | %FileCheck %s --check-prefix=DISASM

  .text
  .globl _start
_start:
.Llocal:
  nop
  loop r6, .Llocal
  loop r6, ext_loop_target
  jmp [r31]

# RELOC: 00000008: R_V850_PC16U ext_loop_target
# DISASM-LABEL: <_start>:
# DISASM: loop r6, -2
# DISASM: loop r6, -14
