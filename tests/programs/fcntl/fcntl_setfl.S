.include "pipe.inc"

    # Clear the flag, set it, then clear it again.
    xor %r12d, %r12d
    call check_flag
    mov $4, %r12d
    call check_flag
    xor %r12d, %r12d
    call check_flag
    jmp success

check_flag:
    # fcntl(pipes[0], F_SETFL, flags)
    mov pipes(%rip), %edi
    mov $4, %esi
    mov %r12d, %edx
    call_sys 92
    expect 0

    # fcntl(pipes[0], F_GETFL)
    mov pipes(%rip), %edi
    mov $3, %esi
    call_sys 92
    and $4, %eax
    cmp %r12d, %eax
    jne fail
    ret
