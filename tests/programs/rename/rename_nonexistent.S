.rodata
path: .asciz "missing"
other: .asciz "other"

.include "check.inc"

    # rename(path, other)
    lea path(%rip), %rdi
    lea other(%rip), %rsi
    expect_error 128, 2 # ENOENT
    jmp success
