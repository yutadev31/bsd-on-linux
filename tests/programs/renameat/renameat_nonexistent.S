.rodata
path: .asciz "missing"
other: .asciz "other"

.include "check.inc"

    # renameat(-100, path, -100, other)
    mov $-100, %rdi
    lea path(%rip), %rsi
    mov $-100, %rdx
    lea other(%rip), %r10
    expect_error 501, 2 # ENOENT
    jmp success
