.section .rodata
missing: .asciz "missing-execve-target"
name: .asciz "test"
variable: .asciz "X=1"

.section .data
argv: .quad name, 0
envp: .quad variable, 0

.section .text
.global _start
_start:
    mov 16(%rsp), %rdi
    cmpb $'t', (%rdi)
    je check

    lea missing(%rip), %rdi
    lea argv(%rip), %rsi
    lea envp(%rip), %rdx
    mov $59, %eax
    syscall
    jnc fail
    cmp $2, %eax
    jne fail

    mov 16(%rsp), %rdi
    lea argv(%rip), %rsi
    lea envp(%rip), %rdx
    mov $59, %eax
    syscall
fail:
    mov $1, %edi
    jmp exit

check:
    cmpq $1, 8(%rsp)
    jne fail
    cmpl $0x74736574, (%rdi)
    jne fail
    mov 32(%rsp), %rax
    cmpl $0x00313d58, (%rax)
    jne fail
    cmpq $0, 40(%rsp)
    jne fail
    xor %edi, %edi
exit:
    mov $1, %eax
    syscall
