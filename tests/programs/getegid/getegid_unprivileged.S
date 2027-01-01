.include "check.inc"

    # getgid()
    call_sys 47
    mov %rax, %r12

    # getegid()
    call_sys 43
    cmp %r12, %rax
    jne fail
    jmp success
