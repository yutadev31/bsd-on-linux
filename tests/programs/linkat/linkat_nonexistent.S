.rodata
path: .asciz "missing"
other: .asciz "other"

.include "check.inc"

    # linkat(-100, path, -100, other, 0)
    mov $-100, %rdi
    lea path(%rip), %rsi
    mov $-100, %rdx
    lea other(%rip), %r10
    xor %r8d, %r8d
    expect_error 495, 2 # ENOENT
    jmp success
