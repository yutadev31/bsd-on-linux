.data
pair: .zero 8
payload: .ascii "abcd"
buffer: .zero 4
send_vectors: .quad payload, 1, payload+1, 3
recv_vectors: .quad buffer, 2, buffer+2, 2
send_header: .quad 0, 0, send_vectors, 2, 0, 0
recv_header: .quad 0, 0, recv_vectors, 2, 0, 0

.include "check.inc"

    # socketpair(AF_UNIX, SOCK_STREAM, 0, pair)
    mov $1, %edi
    mov $1, %esi
    xor %edx, %edx
    lea pair(%rip), %r10
    call_sys 135
    expect 0

    # sendmsg(pair[0], &send_header, 0)
    mov pair(%rip), %edi
    lea send_header(%rip), %rsi
    xor %edx, %edx
    call_sys 28
    expect 4

    # shutdown(pair[0], SHUT_WR)
    mov pair(%rip), %edi
    mov $1, %esi
    call_sys 134
    expect 0

    # recvmsg(pair[1], &recv_header, MSG_WAITALL)
    mov pair+4(%rip), %edi
    lea recv_header(%rip), %rsi
    mov $0x40, %edx
    call_sys 27
    expect 4
    cmpl $0x40, recv_header+44(%rip)
    jne fail
    mov payload(%rip), %eax
    cmp buffer(%rip), %eax
    jne fail

    # read(pair[1], buffer, 4)
    mov pair+4(%rip), %edi
    lea buffer(%rip), %rsi
    mov $4, %edx
    call_sys 3
    expect 0

    # close(pair[0])
    close_fd pair(%rip)
    # close(pair[1])
    close_fd pair+4(%rip)
    jmp success
