.include "check.inc"

    # pread(-1, NULL, 1, 0)
    mov $-1, %rdi
    xor %esi, %esi
    mov $1, %rdx
    xor %r10d, %r10d
    expect_error 475, 9 # EBADF
    jmp success
