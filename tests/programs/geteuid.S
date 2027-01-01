.include "check.inc"

    # geteuid()

    call_sys 25

    cmp $-1, %eax
    je fail
    jmp success
