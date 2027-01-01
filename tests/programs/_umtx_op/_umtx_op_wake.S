.data
.align 8
word: .quad 0

.include "check.inc"

    # _umtx_op(word, UMTX_OP_WAKE_PRIVATE, 1, NULL, NULL)
    lea word(%rip), %rdi
    mov $16, %esi
    mov $1, %edx
    xor %r10d, %r10d
    xor %r8d, %r8d
    call_sys 454
    expect 0
    jmp success
