.bss
status: .zero 4

.include "check.inc"

    # fork()
    call_sys 2
    test %rax, %rax
    jz child

    # wait4(child_pid, status, 0, NULL)
    mov %rax, %r12
    mov %rax, %rdi
    lea status(%rip), %rsi
    xor %edx, %edx
    xor %r10d, %r10d
    call_sys 7
    cmp %r12, %rax
    jne fail
    jmp success

child:
    mov $42, %edi
    jmp finish
