.include "child.inc"
.include "pipe.inc"

    fork_child
    mov %eax, %r12d
    close_fd pipes

    # The child blocks until the parent closes the last writer.
    mov %r12d, %edi
    lea status(%rip), %rsi
    mov $1, %edx
    xor %r10d, %r10d
    call_sys 7
    expect 0

    close_fd pipes+4
    mov %r12d, %edi
    lea status(%rip), %rsi
    xor %edx, %edx
    xor %r10d, %r10d
    call_sys 7
    cmp %r12d, %eax
    jne fail
    cmpl $0, status(%rip)
    jne fail
    jmp success

child:
    close_fd pipes+4
    mov pipes(%rip), %edi
    lea status(%rip), %rsi
    mov $1, %edx
    call_sys 3
    expect 0
    jmp success
