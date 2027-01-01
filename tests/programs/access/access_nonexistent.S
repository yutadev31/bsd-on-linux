.rodata
path: .asciz "missing"

.include "check.inc"

    # access(path, 0)
    lea path(%rip), %rdi
    xor %esi, %esi
    expect_error 33, 2 # ENOENT
    jmp success
