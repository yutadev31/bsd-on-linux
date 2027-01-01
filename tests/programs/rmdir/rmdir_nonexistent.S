.rodata
path: .asciz "missing"

.include "check.inc"

    # rmdir(path)
    lea path(%rip), %rdi
    expect_error 137, 2 # ENOENT
    jmp success
