.rodata
path: .asciz "missing"

.bss
buffer: .zero 256

.include "check.inc"

    # readlink(path, buffer, 8)
    lea path(%rip), %rdi
    lea buffer(%rip), %rsi
    mov $8, %rdx
    expect_error 58, 2 # ENOENT
    jmp success
