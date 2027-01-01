.include "child.inc"
.include "check.inc"

    # issetugid()
    call_sys 253
    mov %rax, %r12

    fork_child
    wait_for_child 0

child:
    # issetugid()
    call_sys 253
    cmp %r12, %rax
    jne fail
    jmp success
