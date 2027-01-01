.include "check.inc"

    # mprotect(1, 4096, 1)
    mov $1, %rdi
    mov $4096, %rsi
    mov $1, %rdx
    expect_error 74, 22 # EINVAL
    jmp success
