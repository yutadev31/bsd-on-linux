.include "check.inc"

    # dup(-1)
    mov $-1, %rdi
    expect_error 41, 9 # EBADF
    jmp success
