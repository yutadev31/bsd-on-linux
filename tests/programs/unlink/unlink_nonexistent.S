.rodata
path: .asciz "missing"

.include "check.inc"

    # unlink(path)
    lea path(%rip), %rdi
    expect_error 10, 2 # ENOENT
    jmp success
