.data
delay: .quad 0, 1000000

.include "check.inc"

    # nanosleep(delay, NULL)
    mov $240, %eax
    lea delay(%rip), %rdi
    xor %esi, %esi
    syscall
    jc fail

    jmp success
