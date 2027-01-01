    # fork()
    call_sys 2
    test %rax, %rax
    jz child

    # wait4(child_pid, status, 0, NULL)
    mov %rax, %rdi
    lea status(%rip), %rsi
    xor %edx, %edx
    xor %r10d, %r10d
    call_sys 7
    cmpl $0x2a00, status(%rip)
    jne fail

    jmp success
