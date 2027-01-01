.include "check.inc"

    # getppid()
    call_sys 39
    test %rax, %rax
    jle fail

    jmp success
