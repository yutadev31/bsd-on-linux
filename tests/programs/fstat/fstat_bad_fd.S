.include "check.inc"

    # fstat(-1, NULL)
    mov $-1, %rdi
    xor %esi, %esi
    expect_error 551, 9 # EBADF
    jmp success
