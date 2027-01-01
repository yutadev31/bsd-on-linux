.bss
buffer: .zero 16

.include "check.inc"

    # clock_gettime(-1, buffer)
    mov $-1, %rdi
    lea buffer(%rip), %rsi
    expect_error 232, 22 # EINVAL
    jmp success
