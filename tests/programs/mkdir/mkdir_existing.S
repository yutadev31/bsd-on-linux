.rodata
path: .asciz "missing"

.include "check.inc"

    # mkdir(path, 0700)
    lea path(%rip), %rdi
    mov $0700, %esi
    call_sys 136

    # mkdir(path, 0700)
    lea path(%rip), %rdi
    mov $0700, %rsi
    expect_error 136, 17 # EEXIST
    jmp success
