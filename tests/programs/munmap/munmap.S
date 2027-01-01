.include "mapping.inc"

    # munmap(mapping, 4096)
    mov %r12, %rdi
    mov $4096, %esi
    call_sys 73

    jmp success
