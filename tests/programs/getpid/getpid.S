.include "check.inc"

    # getpid()
    mov $20, %eax
    syscall
    jc fail
    test %eax, %eax
    jle fail

    jmp success
