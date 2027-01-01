.include "signal.inc"

    # getpid()
    mov $20, %eax
    syscall
    jc fail
    mov %eax, %edi

    # kill(pid, 0)
    mov $37, %eax
    xor %esi, %esi
    syscall
    jc fail
    cmpl $0, received(%rip)
    jne fail

    jmp success
