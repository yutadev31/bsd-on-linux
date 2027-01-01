.bss
buffer: .zero 4

.include "file.inc"

    # pwrite(source_fd, source, 6, 0)
    mov %r12d, %edi
    lea source(%rip), %rsi
    mov $6, %edx
    xor %r10d, %r10d
    call_sys 476
    expect 6

    # pread(source_fd, buffer, 4, 0)
    mov %r12d, %edi
    lea buffer(%rip), %rsi
    mov $4, %edx
    xor %r10d, %r10d
    call_sys 475
    expect 4
    cmpl $0x72756f73, buffer(%rip)
    jne fail

    jmp success
