.include "check.inc"

    # read(-1, NULL, 1)
    mov $-1, %rdi
    xor %esi, %esi
    mov $1, %rdx
    expect_error 3, 9 # EBADF
    jmp success
