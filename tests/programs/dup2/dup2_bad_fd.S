.include "check.inc"

    # dup2(-1, 10)
    mov $-1, %rdi
    mov $10, %rsi
    expect_error 90, 9 # EBADF
    jmp success
