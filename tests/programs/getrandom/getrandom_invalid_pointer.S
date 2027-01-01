.include "check.inc"

    # getrandom(NULL, 8, 0)
    xor %edi, %edi
    mov $8, %rsi
    xor %edx, %edx
    expect_error 563, 14 # EFAULT
    jmp success
