.data
.align 8
done: .quad 1
zero_timeout: .quad 0, 0

.include "check.inc"

    # A mismatched private wait returns immediately.
    # _umtx_op(done, UMTX_OP_WAIT_UINT_PRIVATE, 0, NULL, NULL)
    mov $454, %eax
    lea done(%rip), %rdi
    mov $15, %esi
    xor %edx, %edx
    xor %r10d, %r10d
    xor %r8d, %r8d
    syscall
    jc fail

    # A matching wait with a zero timeout returns ETIMEDOUT.
    # _umtx_op(done, UMTX_OP_WAIT_UINT_PRIVATE, 1, 16, zero_timeout)
    mov $454, %eax
    mov $1, %edx
    mov $16, %r10d
    lea zero_timeout(%rip), %r8
    syscall
    jnc fail
    cmp $60, %eax
    jne fail

    jmp success
