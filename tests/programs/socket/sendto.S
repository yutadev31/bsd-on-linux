.set kind, 2
.data
payload: .ascii "udp"

.bss
buffer: .zero 3

.include "inet.inc"

    # sendto(client, payload, 3, 0, &address, 16)
    mov %r13d, %edi
    lea payload(%rip), %rsi
    mov $3, %edx
    xor %r10d, %r10d
    lea address(%rip), %r8
    mov $16, %r9d
    call_sys 133
    expect 3

    # recvfrom(server, buffer, 3, MSG_DONTWAIT, &peer, &length)
    mov %r12d, %edi
    lea buffer(%rip), %rsi
    mov $3, %edx
    mov $0x80, %r10d
    lea peer(%rip), %r8
    lea length(%rip), %r9
    call_sys 29
    expect 3
    check_address peer

    # getsockname(client, &address, &length)
    mov %r13d, %edi
    lea address(%rip), %rsi
    lea length(%rip), %rdx
    call_sys 32
    expect 0
    mov address+2(%rip), %ax
    cmp peer+2(%rip), %ax
    jne fail

    lea payload(%rip), %rsi
    lea buffer(%rip), %rdi
    mov $3, %ecx
    repe cmpsb
    jne fail

    # close(client)
    close_fd %r13d
    # close(server)
    close_fd %r12d
    jmp success
