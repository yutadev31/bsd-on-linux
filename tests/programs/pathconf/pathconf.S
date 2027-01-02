.include "file.inc"

    # pathconf(source, _PC_ACL_NFS4)
    lea source(%rip), %rdi
    mov $64, %esi
    call_sys 191
    jmp success
