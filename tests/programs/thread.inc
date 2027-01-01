.section .data
.align 8
params:
    .quad child, 42, stack, 1048576, tls, 8, child_tid, parent_tid
    .zero 40
tls:
    .quad 123
child_tid:
    .quad 0
parent_tid:
    .quad 0
done:
    .quad 0
delay:
    .quad 2, 0

.section .bss
.align 16
stack:
    .zero 1048576

.section .text
.global _start
_start:
    # thr_new(params, 104)
    mov $455, %eax
    lea params(%rip), %rdi
    mov $104, %esi
    syscall
    jc fail

    mov parent_tid(%rip), %rax
    test %rax, %rax
    jz fail
    cmp child_tid(%rip), %rax
    jne fail

    # _umtx_op(done, UMTX_OP_WAIT, 0, 16, delay)
    mov $454, %eax
    lea done(%rip), %rdi
    mov $2, %esi
    xor %edx, %edx
    mov $16, %r10d
    lea delay(%rip), %r8
    syscall
    jc fail
    cmpq $1, done(%rip)
    jne fail
