.bss
buffer: .zero 256

.include "file.inc"

    # ftruncate(source_fd, 3)
    mov %r12d, %edi
    mov $3, %esi
    call_sys 480

    # fstat(source_fd, buffer)
    mov %r12d, %edi
    lea buffer(%rip), %rsi
    call_sys 551
    cmpq $3, buffer+112(%rip)
    jne fail

    jmp success
