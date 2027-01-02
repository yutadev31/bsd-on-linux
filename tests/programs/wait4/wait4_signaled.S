.include "child.inc"
.include "check.inc"

    fork_child
    # FreeBSD SIGUSR1 is 30.
    wait_for_child 30

child:
    call_sys 20
    mov %eax, %edi
    mov $30, %esi
    call_sys 37
    jmp fail
