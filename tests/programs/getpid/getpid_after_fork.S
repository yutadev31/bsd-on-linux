.include "child.inc"
.include "check.inc"

    # getpid()
    call_sys 20
    mov %rax, %r12

    fork_child
    wait_for_child 0

child:
    # getpid()
    call_sys 20
    cmp %r12, %rax
    je fail
    jmp success
