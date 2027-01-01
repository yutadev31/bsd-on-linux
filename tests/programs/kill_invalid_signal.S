.include "check.inc"

    # getpid()
    call_sys 20

    # kill(pid, 999)
    mov %eax, %edi
    mov $999, %rsi
    expect_error 37, 22 # EINVAL
    jmp success
