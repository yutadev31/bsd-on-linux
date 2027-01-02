.rodata
file: .asciz "file"

.data
lock:
    .quad 12, 34
    .long 0
    .short 3, 0
    .quad 0

.include "child.inc"
.include "check.inc"

    # Open a private file and acquire a write lock before forking.
    # open(file, O_RDWR | O_CREAT | O_EXCL, 0600)
    lea file(%rip), %rdi
    mov $0xa02, %esi
    mov $0600, %edx
    call_sys 5
    mov %eax, %r12d

    # fcntl(fd, F_SETLK, lock)
    mov %r12d, %edi
    mov $12, %esi
    lea lock(%rip), %rdx
    call_sys 92

    # getpid()
    call_sys 20
    mov %eax, %r13d
    fork_child
    wait_for_child 0

child:
    # Query a conflicting read lock over the entire file.
    # fcntl(fd, F_GETLK, lock)
    movq $0, lock(%rip)
    movq $0, lock+8(%rip)
    movw $1, lock+20(%rip)
    mov %r12d, %edi
    mov $11, %esi
    lea lock(%rip), %rdx
    call_sys 92

    cmpq $12, lock(%rip)
    jne fail
    cmpq $34, lock+8(%rip)
    jne fail
    cmpl %r13d, lock+16(%rip)
    jne fail
    cmpw $3, lock+20(%rip)
    jne fail
    jmp success
