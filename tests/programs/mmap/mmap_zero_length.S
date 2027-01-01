.include "check.inc"

    # mmap(NULL, 0, 3, 0x1002, -1, 0)
    xor %edi, %edi
    xor %esi, %esi
    mov $3, %rdx
    mov $0x1002, %r10
    mov $-1, %r8
    xor %r9d, %r9d
    expect_error 477, 22 # EINVAL
    jmp success
