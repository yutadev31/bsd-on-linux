.bss
time: .zero 16

.include "check.inc"

    # clock_gettime(CLOCK_MONOTONIC, time)
    mov $232, %eax
    mov $4, %edi
    lea time(%rip), %rsi
    syscall
    jc fail

    jmp success
