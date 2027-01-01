.bss
buffer: .zero 256

.include "file.inc"

    # fstat(source_fd, buffer)
    mov %r12d, %edi
    lea buffer(%rip), %rsi
    call_sys 551
    cmpq $0, buffer+112(%rip)
    jne fail

    jmp success
