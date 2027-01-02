.include "file.inc"

    mov %r12d, %edi
    call_sys 550
    expect 0

    mov $-1, %rdi
    expect_error 550, 9 # EBADF
    jmp success
