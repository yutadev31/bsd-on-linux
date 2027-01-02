.include "file.inc"

    # fsync(source_fd)
    mov %r12d, %edi
    call_sys 95
    expect 0

    # fsync(-1)
    mov $-1, %rdi
    expect_error 95, 9 # EBADF
    jmp success
