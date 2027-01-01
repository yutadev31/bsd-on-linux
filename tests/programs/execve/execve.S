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
    mov %rdi, %r12
    mov 8(%r12), %rdi
    cmpb $'t', (%rdi)
    je check

    # execve(missing, argv, envp)
    lea missing(%rip), %rdi
    lea argv(%rip), %rsi
    lea envp(%rip), %rdx
    mov $59, %eax
    syscall
    jnc fail
    cmp $2, %eax
    jne fail

    # execve(argv[0], argv, envp)
    mov 8(%r12), %rdi
    lea argv(%rip), %rsi
    lea envp(%rip), %rdx
    mov $59, %eax
    syscall
fail:
    mov $1, %edi
    jmp exit

check:
    cmpq $1, 0(%r12)
    jne fail
    cmpl $0x74736574, (%rdi)
    jne fail
    mov 24(%r12), %rax
    cmpl $0x00313d58, (%rax)
    jne fail
    cmpq $0, 32(%r12)
    jne fail
    xor %edi, %edi
exit:
    # exit(status)
    mov $1, %eax
    syscall
