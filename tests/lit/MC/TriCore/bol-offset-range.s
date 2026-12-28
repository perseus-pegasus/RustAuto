# RUN: %llvm-mc -triple=tricore-unknown-none-eabi -mcpu=tc37x -filetype=obj %s -o %t.o
# RUN: %llvm-objdump -d --mcpu=tc37x %t.o | %FileCheck %s
# RUN: %not %llvm-mc -triple=tricore-unknown-none-eabi -mcpu=tc37x --defsym=TEST_ERR=1 %s -o /dev/null 2>&1 | %FileCheck %s --check-prefix=ERR

	.text
	.globl bol_test
bol_test:
	ld.w d2, [a4]1024
	st.w [a4]1024, d2
	ld.a a2, [a4]-1024
	st.a [a4]-1024, a2
	ret
.ifdef TEST_ERR
	ld.w d2, [a4]40000
	ld.d e2, [a4]1024
.endif

# CHECK-LABEL: <bol_test>:
# CHECK: ld.w d2, [a4]1024
# CHECK: st.w [a4]1024, d2
# CHECK: ld.a a2, [a4]-1024
# CHECK: st.a [a4]-1024, a2
# ERR: error: ld.w offset out of range (expected simm16)
# ERR: error: ld.d offset out of range (expected simm10)
