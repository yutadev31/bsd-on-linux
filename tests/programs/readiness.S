.data
descriptor: .long -1
    .short 4, 0
write_set: .quad 0
timeout: .quad 1, 0
mask: .quad 0, 0

.include "pipe.inc"

    # poll(descriptor, 1, NULL)
    mov pipes+4(%rip), %ecx
    mov %ecx, descriptor(%rip)
    lea descriptor(%rip), %rdi
    mov $1, %esi
    xor %edx, %edx
    call_sys 209
    expect 1
    cmpw $4, descriptor+6(%rip)
    jne fail

    # ppoll(descriptor, 1, timeout, mask)
    movw $0, descriptor+6(%rip)
    lea timeout(%rip), %rdx
    lea mask(%rip), %r10
    call_sys 545
    expect 1
    cmpw $4, descriptor+6(%rip)
    jne fail

    mov pipes+4(%rip), %edi
    mov %edi, %r12d
    inc %edi
    xor %esi, %esi
    lea write_set(%rip), %rdx
    xor %r10d, %r10d
    lea timeout(%rip), %r8
    bts %r12, (%rdx)

    # select(pipes[1] + 1, NULL, write_set, NULL, timeout)
    call_sys 93
    expect 1
    bt %r12, (%rdx)
    jnc fail

    # pselect(pipes[1] + 1, NULL, write_set, NULL, timeout, mask)
    lea mask(%rip), %r9
    call_sys 522
    expect 1
    bt %r12, (%rdx)
    jnc fail
    cmpq $1, timeout(%rip)
    jne fail
    jmp success
