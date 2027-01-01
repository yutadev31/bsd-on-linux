.include "directory.inc"

    # fchdir(dir_fd)
    mov %r13d, %edi
    call_sys 13
    jmp success
