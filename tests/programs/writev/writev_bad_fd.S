.include "check.inc"

    # writev(-1, NULL, 0)
    mov $-1, %rdi
    xor %esi, %esi
    xor %edx, %edx
    expect_error 121, 9 # EBADF
    jmp success
