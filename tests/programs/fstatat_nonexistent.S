.rodata
path: .asciz "missing"

.bss
buffer: .zero 256

.include "check.inc"

    # fstatat(-100, path, buffer, 0)
    mov $-100, %rdi
    lea path(%rip), %rsi
    lea buffer(%rip), %rdx
    xor %r10d, %r10d
    expect_error 552, 2 # ENOENT
    jmp success
