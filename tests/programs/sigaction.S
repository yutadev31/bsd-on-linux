.bss
previous: .zero 32

.include "signal.inc"

    # sigaction(SIGUSR1, NULL, previous)
    mov $416, %eax
    mov $30, %edi
    xor %esi, %esi
    lea previous(%rip), %rdx
    syscall
    jc fail
    lea receive(%rip), %rax
    cmp %rax, previous(%rip)
    jne fail
    jmp success
