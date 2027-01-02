.rodata
file: .asciz "file"

.data
old_lock:
    .quad 0, 0
    .long 0
    .short 1, 0

.include "check.inc"

    # open(file, O_RDWR | O_CREAT | O_EXCL, 0600)
    lea file(%rip), %rdi
    mov $0xa02, %esi
    mov $0600, %edx
    call_sys 5

    # F_OGETLK reports F_UNLCK when no conflicting lock exists.
    # fcntl(fd, F_OGETLK, old_lock)
    mov %eax, %edi
    mov $7, %esi
    lea old_lock(%rip), %rdx
    call_sys 92
    expect 0
    cmpw $2, old_lock+20(%rip)
    jne fail
    jmp success
