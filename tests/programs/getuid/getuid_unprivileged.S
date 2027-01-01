.include "check.inc"

    # geteuid()
    call_sys 25
    mov %rax, %r12

    # getuid()
    call_sys 24
    cmp %r12, %rax
    jne fail
    jmp success
