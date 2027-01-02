.bss
buffer: .zero 1024

.include "file.inc"

    # fchmodat(fd, source, 0640, 0)
    mov $-100, %edi # AT_FDCWD
    lea source(%rip), %rsi
    mov $0640, %edx
    xor %r10d, %r10d
    call_sys 490
    expect 0

    # fstat(fd, buffer)
    mov %r12d, %edi
    lea buffer(%rip), %rsi
    call_sys 551
    movzwl buffer+24(%rip), %eax
    and $0777, %eax
    expect 0640
    jmp success
