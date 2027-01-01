.include "pipe.inc"

    # dup(pipes[0])
    mov pipes(%rip), %edi
    call_sys 41
    mov %eax, %r12d

    cmp pipes(%rip), %eax
    je fail

    jmp success
