.rodata
file: .asciz "file"
hard: .asciz "hard"
alias: .asciz "alias"

.bss
buffer: .zero 1024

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

    # linkat(dir_fd, hard, dir_fd, alias, 0)
    mov %r13d, %edi
    lea hard(%rip), %rsi
    mov %r13d, %edx
    lea alias(%rip), %r10
    xor %r8d, %r8d
    call_sys 495

    # fstatat(dir_fd, alias, buffer, 0)
    mov %r13d, %edi
    lea alias(%rip), %rsi
    lea buffer(%rip), %rdx
    xor %r10d, %r10d
    call_sys 552
    cmpq $3, buffer+16(%rip)
    jne fail

    jmp success
