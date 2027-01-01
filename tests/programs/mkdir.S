.rodata
directory: .asciz "work"

.include "check.inc"

    # mkdir(directory, 0700)
    lea directory(%rip), %rdi
    mov $0700, %esi
    call_sys 136

    jmp success
