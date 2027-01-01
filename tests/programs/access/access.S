.rodata
dot: .asciz "."

.include "check.inc"

    # access(dot, F_OK)
    lea dot(%rip), %rdi
    xor %esi, %esi
    call_sys 33

    jmp success
