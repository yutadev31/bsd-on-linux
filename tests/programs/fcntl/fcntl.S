.include "pipe.inc"

    # fcntl(pipes[0], F_GETFD)
    mov pipes(%rip), %edi
    mov $1, %esi
    call_sys 92
    expect 1

    jmp success
