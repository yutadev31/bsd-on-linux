.bss
buffer: .zero 1024
base: .zero 8

.include "directory.inc"

    # getdirentries(dir_fd, buffer, 1024, &base)
    mov %r13d, %edi
    lea buffer(%rip), %rsi
    mov $1024, %edx
    lea base(%rip), %r10
    call_sys 554
    test %rax, %rax
    jz fail

    jmp success
