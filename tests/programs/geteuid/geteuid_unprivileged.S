.include "check.inc"

    # getuid()
    call_sys 24
    mov %rax, %r12

    # geteuid()
    call_sys 25
    cmp %r12, %rax
    jne fail
    jmp success
