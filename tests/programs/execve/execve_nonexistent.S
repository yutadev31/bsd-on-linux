.rodata
path: .asciz "missing"

.data
buffer: .quad path, 0

.include "check.inc"

    # execve(path, buffer, NULL)
    lea path(%rip), %rdi
    lea buffer(%rip), %rsi
    xor %edx, %edx
    expect_error 59, 2 # ENOENT
    jmp success
