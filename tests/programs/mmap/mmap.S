.include "mapping.inc"

    cmpb $42, (%r12)
    jne fail

    jmp success
