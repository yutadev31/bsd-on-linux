.include "pipe.inc"

    mov pipes(%rip), %eax
    cmp pipes+4(%rip), %eax
    je fail

    jmp success
