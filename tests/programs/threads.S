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
zero_timeout:
    .quad 0, 0
delay:
    .quad 2, 0

.section .bss
.align 16
stack:
    .zero 1048576

.section .text
.global _start
_start:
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

    # A mismatched private wait returns immediately.
    mov $454, %eax
    lea done(%rip), %rdi
    mov $15, %esi
    xor %edx, %edx
    syscall
    jc fail

    # A matching wait with a zero timeout returns ETIMEDOUT.
    mov $454, %eax
    mov $1, %edx
    lea zero_timeout(%rip), %r8
    syscall
    jnc fail
    cmp $60, %eax
    jne fail

    xor %edi, %edi
    jmp exit

child:
    cmp $42, %rdi
    jne fail
    cmpq $123, %fs:0
    jne fail
    mov $432, %eax
    lea -8(%rsp), %rdi
    syscall
    jc fail
    mov -8(%rsp), %rax
    cmp child_tid(%rip), %rax
    jne fail

    mov $431, %eax
    lea done(%rip), %rdi
    syscall
fail:
    mov $1, %edi
exit:
    mov $1, %eax
    syscall
