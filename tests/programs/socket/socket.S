.set kind, 1
.include "inet.inc"

    # listen(server, 1)
    mov %r12d, %edi
    mov $1, %esi
    call_sys 106
    expect 0

    mov %r13d, %edi
    lea address(%rip), %rsi
    mov $16, %edx
    call_sys 98
    expect 0

    mov %r12d, %edi
    lea peer(%rip), %rsi
    lea length(%rip), %rdx
    call_sys 30
    mov %eax, %r14d
    check_address peer
    mov peer+2(%rip), %r15w

    mov %r13d, %edi
    lea peer(%rip), %rsi
    lea length(%rip), %rdx
    call_sys 31
    expect 0
    check_address peer
    mov address+2(%rip), %ax
    cmp peer+2(%rip), %ax
    jne fail

    mov %r13d, %edi
    lea peer(%rip), %rsi
    lea length(%rip), %rdx
    call_sys 32
    expect 0
    check_address peer
    cmp peer+2(%rip), %r15w
    jne fail

    close_fd %r14d
    close_fd %r13d
    close_fd %r12d
    jmp success
