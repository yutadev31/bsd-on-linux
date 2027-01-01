.rodata
file: .asciz "file"
alias: .asciz "alias"

.include "directory.inc"

    # openat(dir_fd, file, O_RDWR | O_CREAT | O_EXCL, 0600)
    mov %r13d, %edi
    lea file(%rip), %rsi
    mov $0xa02, %edx
    mov $0600, %r10d
    call_sys 499

    # linkat(dir_fd, file, dir_fd, alias, 0)
    mov %r13d, %edi
    lea file(%rip), %rsi
    mov %r13d, %edx
    lea alias(%rip), %r10
    xor %r8d, %r8d
    call_sys 495

    jmp success
