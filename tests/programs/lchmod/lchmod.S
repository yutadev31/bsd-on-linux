.bss
buffer: .zero 1024

.include "file.inc"

    # lchmod(source, 0640)
    lea source(%rip), %rdi
    mov $0640, %esi
    call_sys 274
    expect 0

    # fstat(fd, buffer)
    mov %r12d, %edi
    lea buffer(%rip), %rsi
    call_sys 551
    movzwl buffer+24(%rip), %eax
    and $0777, %eax
    expect 0640
    jmp success
