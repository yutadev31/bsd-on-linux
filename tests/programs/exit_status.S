.include "child.inc"
.include "check.inc"

    fork_child
    wait_for_child 0xff00

child:
    # exit(255)
    mov $255, %edi
    mov $1, %eax
    syscall
    ud2
