.rodata
path: .asciz "missing"

.include "check.inc"

    # lpathconf(path, 64)
    lea path(%rip), %rdi
    mov $64, %rsi
    expect_error 513, 2 # ENOENT
    jmp success
