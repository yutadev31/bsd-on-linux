.include "mapping.inc"

    # mprotect(mapping, 4096, PROT_READ)
    mov %r12, %rdi
    mov $4096, %esi
    mov $1, %edx
    call_sys 74
    cmpb $42, (%r12)
    jne fail

    jmp success
