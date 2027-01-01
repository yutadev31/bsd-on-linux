.rodata
path: .asciz "missing"
other: .asciz "other"

.include "check.inc"

    # mkdir(path, 0700)
    lea path(%rip), %rdi
    mov $0700, %esi
    call_sys 136

    # symlink(other, path)
    lea other(%rip), %rdi
    lea path(%rip), %rsi
    expect_error 57, 17 # EEXIST
    jmp success
