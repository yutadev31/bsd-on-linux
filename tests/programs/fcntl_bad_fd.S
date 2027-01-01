.include "check.inc"

    # fcntl(-1, 1)
    mov $-1, %rdi
    mov $1, %rsi
    expect_error 92, 9 # EBADF
    jmp success
