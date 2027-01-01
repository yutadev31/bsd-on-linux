.rodata
path: .asciz "missing"

.include "check.inc"

    # openat(-100, path, 0)
    mov $-100, %rdi
    lea path(%rip), %rsi
    xor %edx, %edx
    expect_error 499, 2 # ENOENT
    jmp success
