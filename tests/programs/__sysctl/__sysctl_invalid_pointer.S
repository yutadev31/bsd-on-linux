.include "check.inc"

    # __sysctl(NULL, 2, NULL, NULL, NULL, 0)
    xor %edi, %edi
    mov $2, %rsi
    xor %edx, %edx
    xor %r10d, %r10d
    xor %r8d, %r8d
    xor %r9d, %r9d
    expect_error 202, 14 # EFAULT
    jmp success
