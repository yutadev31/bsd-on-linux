.include "check.inc"

    # getegid()
    call_sys 43
    mov %rax, %r12

    # getgid()
    call_sys 47
    cmp %r12, %rax
    jne fail
    jmp success
