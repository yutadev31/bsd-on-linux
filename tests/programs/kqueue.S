.data
change: .quad 0
    .short -1, 0x21
    .long 0
    .quad 0, 42
    .zero 32
timeout: .quad 0, 0
event: .zero 64
payload: .byte 1

.macro poll_events number
    mov %r12d, %edi
    lea event(%rip), %r10
    mov $1, %r8d
    lea timeout(%rip), %r9
    call_sys \number
.endm

.set use_failure_register, 1
.include "pipe.inc"

    mov $2, %r13d
    # kqueue()
    call_sys 362

    mov %eax, %r12d
    mov pipes(%rip), %eax
    mov %eax, change(%rip)

    mov $3, %r13d
    # kevent(kq, change, 1, event, 1, timeout)
    lea change(%rip), %rsi
    mov $1, %edx
    poll_events 560
    expect 0

    mov $4, %r13d
    # write(pipes[1], payload, 1)
    mov pipes+4(%rip), %edi
    lea payload(%rip), %rsi
    mov $1, %edx
    call_sys 4
    expect 1

    mov $5, %r13d
    # kevent(kq, NULL, 0, event, 1, timeout)
    xor %esi, %esi
    xor %edx, %edx
    poll_events 560
    expect 1
    mov $6, %r13d
    cmpq $1, event+16(%rip)
    jne fail
    mov $7, %r13d
    cmpq $42, event+24(%rip)
    jne fail

    mov $8, %r13d
    # kevent(kq, NULL, 0, event, 1, timeout)
    xor %esi, %esi
    xor %edx, %edx
    poll_events 560
    expect 0

    mov $9, %r13d
    # kevent(kq, change, 1, event, 1, timeout)
    movw $-11, change+8(%rip)
    movw $0x11, change+10(%rip)
    movl $0x1000000, change+12(%rip)
    lea change(%rip), %rsi
    mov $1, %edx
    poll_events 560
    expect 0

    # Trigger the registered user event.
    movw $0, change+10(%rip)
    lea change(%rip), %rsi
    mov $1, %edx
    poll_events 560
    expect 1
    mov $10, %r13d
    cmpw $-11, event+8(%rip)
    jne fail

    mov $11, %r13d
    # freebsd11_kevent(kq, change, 1, event, 1, timeout)
    movw $-7, change+8(%rip)
    movw $0x11, change+10(%rip)
    movl $0, change+12(%rip)
    movq $1, change+16(%rip)
    movq $1, timeout(%rip)
    lea change(%rip), %rsi
    mov $1, %edx
    poll_events 363
    expect 1
    mov $12, %r13d
    cmpw $-7, event+8(%rip)
    jne fail
    mov $13, %r13d
    cmpq $1, event+16(%rip)
    jl fail

    mov $14, %r13d
    # close(kq)
    close_fd %r12d

    mov $15, %r13d
    # kevent(kq, change, 1, event, 1, timeout)
    mov %r12d, %edi
    lea change(%rip), %rsi
    mov $1, %edx
    lea event(%rip), %r10
    mov $1, %r8d
    lea timeout(%rip), %r9
    expect_error 560, 9
    jmp success
