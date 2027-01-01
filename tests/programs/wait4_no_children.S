.include "check.inc"

    # wait4(-1, NULL, 0, NULL)
    mov $-1, %rdi
    xor %esi, %esi
    xor %edx, %edx
    xor %r10d, %r10d
    expect_error 7, 10 # ECHILD
    jmp success
