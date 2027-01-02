.rodata
file: .asciz "file"
symbol: .asciz "symbol"
direct: .asciz "direct"
followed: .asciz "followed"

.bss
buffer: .zero 1024

.include "directory.inc"

    # openat(dir_fd, file, O_RDWR | O_CREAT | O_EXCL, 0600)
    mov %r13d, %edi
    lea file(%rip), %rsi
    mov $0xa02, %edx
    mov $0600, %r10d
    call_sys 499

    # symlink(file, symbol)
    lea file(%rip), %rdi
    lea symbol(%rip), %rsi
    call_sys 57

    lea direct(%rip), %r10
    xor %r8d, %r8d
    call link_symbol

    lea followed(%rip), %r10
    mov $0x400, %r8d
    call link_symbol

    # The first alias is itself a symbolic link.
    # readlink(direct, buffer, 1024)
    lea direct(%rip), %rdi
    lea buffer(%rip), %rsi
    mov $1024, %edx
    call_sys 58
    expect 4
    cmpl $0x656c6966, buffer(%rip)
    jne fail

    # The second alias shares the target's inode.
    lea file(%rip), %rsi
    call stat_file
    mov %rax, %r12
    lea followed(%rip), %rsi
    call stat_file
    cmp %r12, %rax
    jne fail
    jmp success

link_symbol:
    # linkat(dir_fd, symbol, dir_fd, target, flags)
    mov %r13d, %edi
    lea symbol(%rip), %rsi
    mov %r13d, %edx
    call_sys 495
    ret

stat_file:
    # fstatat(dir_fd, path, buffer, AT_SYMLINK_NOFOLLOW)
    mov %r13d, %edi
    lea buffer(%rip), %rdx
    mov $0x200, %r10d
    call_sys 552
    mov buffer+8(%rip), %rax
    ret
