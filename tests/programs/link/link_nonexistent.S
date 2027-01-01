.rodata
path: .asciz "missing"
other: .asciz "other"

.include "check.inc"

    # link(path, other)
    lea path(%rip), %rdi
    lea other(%rip), %rsi
    expect_error 9, 2 # ENOENT
    jmp success
