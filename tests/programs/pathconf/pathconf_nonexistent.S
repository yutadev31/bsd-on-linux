.rodata
path: .asciz "missing"

.include "check.inc"

    # pathconf(path, 64)
    lea path(%rip), %rdi
    mov $64, %rsi
    expect_error 191, 2 # ENOENT
    jmp success
