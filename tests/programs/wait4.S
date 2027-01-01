.include "child.inc"
.include "check.inc"

    fork_child
    wait_for_child 0x2a00

child:
    mov $42, %edi
    jmp finish
