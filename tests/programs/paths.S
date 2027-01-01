.rodata
directory: .asciz "work"
dot: .asciz "."
file: .asciz "file"
hard: .asciz "hard"
alias: .asciz "alias"
symbol: .asciz "symbol"
moved: .asciz "moved"

.bss
buffer: .zero 1024
base: .zero 8

.include "check.inc"
    # open(dot, O_RDONLY | O_DIRECTORY)
    lea dot(%rip), %rdi
    mov $0x20000, %esi
    call_sys 5
    mov %eax, %r12d

    # mkdir(directory, 0700)
    lea directory(%rip), %rdi
    mov $0700, %esi
    call_sys 136

    # chdir(directory)
    lea directory(%rip), %rdi
    call_sys 12

    # __getcwd(buffer, 1024)
    lea buffer(%rip), %rdi
    mov $1024, %esi
    call_sys 326
    cmpb $'/', buffer(%rip)
    jne fail

    # open(dot, O_RDONLY | O_DIRECTORY)
    lea dot(%rip), %rdi
    mov $0x20000, %esi
    call_sys 5
    mov %eax, %r13d

    # openat(dir_fd, file, O_RDWR | O_CREAT | O_EXCL, 0600)
    mov %r13d, %edi
    lea file(%rip), %rsi
    mov $0xa02, %edx
    mov $0600, %r10d
    call_sys 499

    # close(file_fd)
    close_fd %eax

    # access(file, F_OK)
    lea file(%rip), %rdi
    xor %esi, %esi
    call_sys 33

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

    # symlink(file, symbol)
    lea file(%rip), %rdi
    lea symbol(%rip), %rsi
    call_sys 57

    # lpathconf(symbol, _PC_ACL_NFS4)
    lea symbol(%rip), %rdi
    mov $64, %esi
    call_sys 513

    # readlink(symbol, buffer, 1024)
    lea symbol(%rip), %rdi
    lea buffer(%rip), %rsi
    mov $1024, %edx
    call_sys 58
    expect 4
    cmpl $0x656c6966, buffer(%rip)
    jne fail

    # rename(symbol, moved)
    lea symbol(%rip), %rdi
    lea moved(%rip), %rsi
    call_sys 128

    # symlinkat(file, dir_fd, symbol)
    lea file(%rip), %rdi
    mov %r13d, %esi
    lea symbol(%rip), %rdx
    call_sys 502

    # getdirentries(dir_fd, buffer, 1024, &base)
    mov %r13d, %edi
    lea buffer(%rip), %rsi
    mov $1024, %edx
    lea base(%rip), %r10
    call_sys 554
    test %rax, %rax
    jz fail

    # unlink(moved)
    lea moved(%rip), %rdi
    call_sys 10

    # renameat(dir_fd, symbol, dir_fd, moved)
    mov %r13d, %edi
    lea symbol(%rip), %rsi
    mov %r13d, %edx
    lea moved(%rip), %r10
    call_sys 501

    # unlinkat(dir_fd, moved, 0)
    mov %r13d, %edi
    lea moved(%rip), %rsi
    xor %edx, %edx
    call_sys 503

    # unlink(alias)
    lea alias(%rip), %rdi
    call_sys 10

    # unlink(hard)
    lea hard(%rip), %rdi
    call_sys 10

    # unlink(file)
    lea file(%rip), %rdi
    call_sys 10

    # close(dir_fd)
    close_fd %r13d
    # fchdir(parent_fd)
    mov %r12d, %edi
    call_sys 13

    # close(parent_fd)
    close_fd %r12d

    # rmdir(directory)
    lea directory(%rip), %rdi
    call_sys 137
    jmp success
