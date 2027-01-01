.include "check.inc"

    # munmap(1, 4096)
    mov $1, %rdi
    mov $4096, %rsi
    expect_error 73, 22 # EINVAL
    jmp success
