.rodata
directory: .asciz "work"

.include "directory.inc"

    lea directory(%rip), %rdi
    mov $0700, %esi
    call_sys 136

    # unlinkat(dir_fd, directory, AT_REMOVEDIR)
    mov %r13d, %edi
    lea directory(%rip), %rsi
    mov $0x800, %edx
    call_sys 503

    lea directory(%rip), %rdi
    mov $0700, %esi
    call_sys 136
    jmp success
