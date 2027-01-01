.include "check.inc"

    # getgid()

    call_sys 47

    cmp $-1, %eax
    je fail
    jmp success
