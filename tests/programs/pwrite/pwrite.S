.include "file.inc"

    # pwrite(source_fd, source, 6, 0)
    mov %r12d, %edi
    lea source(%rip), %rsi
    mov $6, %edx
    xor %r10d, %r10d
    call_sys 476
    expect 6

    jmp success
