.rodata
directory: .asciz "work"

.include "directory.inc"

    # mkdir(directory, 0700)
    lea directory(%rip), %rdi
    mov $0700, %esi
    call_sys 136

    # chdir(directory)
    lea directory(%rip), %rdi
    call_sys 12

    # fchdir(parent_fd)
    mov %r13d, %edi
    call_sys 13

    jmp success
