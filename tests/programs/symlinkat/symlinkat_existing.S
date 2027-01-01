.rodata
path: .asciz "missing"
other: .asciz "other"

.include "check.inc"

    # mkdir(path, 0700)
    lea path(%rip), %rdi
    mov $0700, %esi
    call_sys 136

    # symlinkat(other, -100, path)
    lea other(%rip), %rdi
    mov $-100, %rsi
    lea path(%rip), %rdx
    expect_error 502, 17 # EEXIST
    jmp success
