.rodata
path: .asciz "missing"

.include "check.inc"

    # chdir(path)
    lea path(%rip), %rdi
    expect_error 12, 2 # ENOENT
    jmp success
