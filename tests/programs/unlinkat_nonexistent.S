.rodata
path: .asciz "missing"

.include "check.inc"

    # unlinkat(-100, path, 0)
    mov $-100, %rdi
    lea path(%rip), %rsi
    xor %edx, %edx
    expect_error 503, 2 # ENOENT
    jmp success
