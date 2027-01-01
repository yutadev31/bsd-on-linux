.include "child.inc"
.include "check.inc"

    # getpid()
    call_sys 20
    mov %rax, %r12

    fork_child
    wait_for_child 0

child:
    # getppid()
    call_sys 39
    cmp %r12, %rax
    jne fail
    jmp success
