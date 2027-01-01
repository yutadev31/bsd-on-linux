.include "mapping.inc"

    # mprotect(mapping + 1, 4095, PROT_READ)
    lea 1(%r12), %rdi
    mov $4095, %esi
    mov $1, %edx
    call_sys 74
    cmpb $42, (%r12)
    jne fail

    jmp success
