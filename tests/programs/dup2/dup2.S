.include "pipe.inc"

    # dup(pipes[0])
    mov pipes(%rip), %edi
    call_sys 41
    mov %eax, %r12d

    # dup2(pipes[1], duplicate_fd)
    mov pipes+4(%rip), %edi
    mov %r12d, %esi
    call_sys 90
    cmp %r12, %rax
    jne fail

    jmp success
