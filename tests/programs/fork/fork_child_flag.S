.include "child.inc"
.include "check.inc"

    fork_child
    test %rdx, %rdx
    jne fail
    wait_for_child 0

child:
    cmp $1, %rdx
    jne fail
    jmp success
