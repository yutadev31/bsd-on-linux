.data
change: .quad 0
    .short -1, 0x21
    .long 0
    .quad 0, 42
    .zero 32
timeout: .quad 0, 0
event: .zero 64
payload: .byte 1

.include "pipe.inc"

    # kqueue()
    call_sys 362

    mov %eax, %r12d
    mov pipes(%rip), %eax
    mov %eax, change(%rip)

    # kevent(kq, change, 1, event, 1, timeout)
    mov %r12d, %edi
    lea change(%rip), %rsi
    mov $1, %edx
    lea event(%rip), %r10
    mov $1, %r8d
    lea timeout(%rip), %r9
    call_sys 560
    expect 0

    # write(pipes[1], payload, 1)
    mov pipes+4(%rip), %edi
    lea payload(%rip), %rsi
    mov $1, %edx
    call_sys 4
    expect 1

    # kevent(kq, NULL, 0, event, 1, timeout)
    mov %r12d, %edi
    xor %esi, %esi
    xor %edx, %edx
    call_sys 560
    expect 1
    cmpq $1, event+16(%rip)
    jne fail
    cmpq $42, event+24(%rip)
    jne fail

    # kevent(kq, NULL, 0, event, 1, timeout)
    call_sys 560
    expect 0

    # kevent(kq, change, 1, event, 1, timeout)
    movw $-11, change+8(%rip)
    movw $0x11, change+10(%rip)
    movl $0x1000000, change+12(%rip)
    lea change(%rip), %rsi
    mov $1, %edx
    call_sys 560
    expect 1
    cmpw $-11, event+8(%rip)
    jne fail

    # freebsd11_kevent(kq, change, 1, event, 1, timeout)
    movw $-7, change+8(%rip)
    movl $0, change+12(%rip)
    movq $1, change+16(%rip)
    movq $1, timeout(%rip)
    call_sys 363
    expect 1
    cmpw $-7, event+8(%rip)
    jne fail
    cmpq $1, event+16(%rip)
    jl fail

    # close(kq)
    close_fd %r12d

    # kevent(kq, change, 1, event, 1, timeout)
    expect_error 560, 9
    jmp success
