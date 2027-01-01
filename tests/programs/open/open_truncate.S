.bss
buffer: .zero 256

.include "file.inc"

    # write(source_fd, source, 6)
    mov %r12d, %edi
    lea source(%rip), %rsi
    mov $6, %edx
    call_sys 4
    expect 6

    # open(source, O_WRONLY | O_TRUNC)
    lea source(%rip), %rdi
    mov $0x401, %esi
    call_sys 5

    # fstat(source_fd, buffer)
    mov %r12d, %edi
    lea buffer(%rip), %rsi
    call_sys 551
    cmpq $0, buffer+112(%rip)
    jne fail
    jmp success
