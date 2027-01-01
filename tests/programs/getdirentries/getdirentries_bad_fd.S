.include "check.inc"

    # getdirentries(-1, NULL, 1024, NULL)
    mov $-1, %rdi
    xor %esi, %esi
    mov $1024, %rdx
    xor %r10d, %r10d
    expect_error 554, 9 # EBADF
    jmp success
