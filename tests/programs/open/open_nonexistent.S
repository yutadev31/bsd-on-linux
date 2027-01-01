.rodata
path: .asciz "missing"

.include "check.inc"

    # open(path, 0)
    lea path(%rip), %rdi
    xor %esi, %esi
    expect_error 5, 2 # ENOENT
    jmp success
