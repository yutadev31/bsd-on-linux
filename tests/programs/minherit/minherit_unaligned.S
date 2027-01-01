.include "check.inc"

    # minherit(1, 4096, 3)
    mov $1, %rdi
    mov $4096, %rsi
    mov $3, %rdx
    expect_error 250, 22 # EINVAL
    jmp success
