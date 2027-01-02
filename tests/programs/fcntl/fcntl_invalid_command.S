.rodata
file: .asciz "file"

.include "check.inc"

    # open(file, O_RDWR | O_CREAT | O_EXCL, 0600)
    lea file(%rip), %rdi
    mov $0xa02, %esi
    mov $0600, %edx
    call_sys 5
    mov %eax, %r12d

    # fcntl(fd, 999, NULL)
    mov %r12d, %edi
    mov $999, %esi
    xor %edx, %edx
    expect_error 92, 22

    jmp success
