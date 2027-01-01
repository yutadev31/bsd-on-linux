.include "check.inc"

    # getegid()

    call_sys 43

    cmp $-1, %eax
    je fail
    jmp success
