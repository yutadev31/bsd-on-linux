.include "signal.inc"

    # A signal delivered during kill must be able to enter syscall dispatch again.
    lea handler(%rip), %rax
    mov %rax, action(%rip)
    mov $416, %eax
    mov $30, %edi
    lea action(%rip), %rsi
    xor %edx, %edx
    syscall
    jc fail

    call_sys 20
    mov %eax, %edi
    mov %eax, %ebx
    mov $30, %esi
    call_sys 37
    cmp %ebx, received(%rip)
    jne fail
    jmp success

handler:
    mov $20, %eax
    syscall
    jc fail
    mov %eax, received(%rip)
    ret
