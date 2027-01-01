.include "check.inc"

    # gettimeofday(1, NULL)
    mov $1, %rdi
    xor %esi, %esi
    expect_error 116, 14 # EFAULT
    jmp success
