.include "file.inc"

    # access(source, F_OK)
    lea source(%rip), %rdi
    xor %esi, %esi
    call_sys 33

    jmp success
