.rodata
file: .asciz "file"

.include "directory.inc"

    # openat(dir_fd, file, O_RDWR | O_CREAT | O_EXCL, 0600)
    mov %r13d, %edi
    lea file(%rip), %rsi
    mov $0xa02, %edx
    mov $0600, %r10d
    call_sys 499

    # unlink(file)
    lea file(%rip), %rdi
    call_sys 10

    jmp success
