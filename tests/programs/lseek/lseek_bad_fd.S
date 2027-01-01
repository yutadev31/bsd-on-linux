.include "check.inc"

    # lseek(-1, 0, 0)
    mov $-1, %rdi
    xor %esi, %esi
    xor %edx, %edx
    expect_error 478, 9 # EBADF
    jmp success
