.include "check.inc"

    # fchdir(-1)
    mov $-1, %rdi
    expect_error 13, 9 # EBADF
    jmp success
