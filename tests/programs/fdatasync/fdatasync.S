.include "file.inc"

    # fdatasync(source_fd)
    mov %r12d, %edi
    call_sys 550
    expect 0

    # fdatasync(-1)
    mov $-1, %rdi
    expect_error 550, 9 # EBADF
    jmp success
