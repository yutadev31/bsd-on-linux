.include "check.inc"

    # getrlimit(3, NULL)
    mov $3, %rdi
    xor %esi, %esi
    expect_error 194, 14 # EFAULT
    jmp success
