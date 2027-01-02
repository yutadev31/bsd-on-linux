.include "pipe.inc"

    # Clear the flag, set it, then clear it again.
    xor %r12d, %r12d
    call check_flag
    mov $1, %r12d
    call check_flag
    xor %r12d, %r12d
    call check_flag
    jmp success

check_flag:
    mov pipes(%rip), %edi
    mov $2, %esi
    mov %r12d, %edx
    call_sys 92
    expect 0

    mov pipes(%rip), %edi
    mov $1, %esi
    call_sys 92
    cmp %r12d, %eax
    jne fail
    ret
