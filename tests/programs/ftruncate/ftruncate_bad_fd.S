.include "check.inc"

    # ftruncate(-1, 0)
    mov $-1, %rdi
    xor %esi, %esi
    expect_error 480, 9 # EBADF
    jmp success
