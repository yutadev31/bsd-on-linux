.rodata
file: .asciz "file"
hard: .asciz "hard"

.include "directory.inc"

    # openat(dir_fd, file, O_RDWR | O_CREAT | O_EXCL, 0600)
    mov %r13d, %edi
    lea file(%rip), %rsi
    mov $0xa02, %edx
    mov $0600, %r10d
    call_sys 499

    # link(file, hard)
    lea file(%rip), %rdi
    lea hard(%rip), %rsi
    call_sys 9

    jmp success
