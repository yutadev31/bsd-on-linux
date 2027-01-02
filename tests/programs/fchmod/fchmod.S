.bss
buffer: .zero 1024

.include "file.inc"

    # fchmod(fd, 0640)
    mov %r12d, %edi
    mov $0640, %esi
    call_sys 124
    expect 0

    # fstat(fd, buffer)
    mov %r12d, %edi
    lea buffer(%rip), %rsi
    call_sys 551
    movzwl buffer+24(%rip), %eax
    and $0777, %eax
    expect 0640
    jmp success
