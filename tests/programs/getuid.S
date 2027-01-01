.include "check.inc"

    # getuid()

    call_sys 24

    cmp $-1, %eax
    je fail
    jmp success
