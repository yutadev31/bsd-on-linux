.include "check.inc"

    # close(-1)
    mov $-1, %rdi
    expect_error 6, 9 # EBADF
    jmp success
