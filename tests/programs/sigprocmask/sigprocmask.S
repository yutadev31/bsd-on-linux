.include "signal.inc"

    # sigprocmask(SIG_BLOCK, mask, NULL)
    mov $340, %eax
    mov $1, %edi
    lea mask(%rip), %rsi
    syscall
    jc fail

    # getpid()
    mov $20, %eax
    syscall
    jc fail
    mov %eax, %edi

    # kill(pid, SIGUSR1)
    mov $37, %eax
    mov $30, %esi
    syscall
    jc fail
    cmpl $0, received(%rip)
    jne fail

    # sigprocmask(SIG_UNBLOCK, mask, NULL)
    mov $340, %eax
    mov $2, %edi
    lea mask(%rip), %rsi
    syscall
    jc fail
    cmpl $30, received(%rip)
    jne fail

    jmp success
