.bss
buffer: .zero 1024

.rodata
missing: .asciz "missing"
symbol: .asciz "symbol"

.include "file.inc"

    # Create a dangling symbolic link.
    # symlink(missing, symbol)
    lea missing(%rip), %rdi
    lea symbol(%rip), %rsi
    call_sys 57

    # Use the caller's IDs so the test works without root.
    # getuid()
    call_sys 24

    # getgid()
    mov %eax, %r13d
    call_sys 47
    mov %eax, %r14d

    # lchown(symbol, uid, gid)
    lea symbol(%rip), %rdi
    mov %r13d, %esi
    mov %r14d, %edx
    call_sys 254
    expect 0

    # fstatat(AT_FDCWD, symbol, buffer, AT_SYMLINK_NOFOLLOW)
    mov $-100, %edi
    lea symbol(%rip), %rsi
    lea buffer(%rip), %rdx
    mov $0x200, %r10d
    call_sys 552
    cmp %r13d, buffer+28(%rip)
    jne fail
    cmp %r14d, buffer+32(%rip)
    jne fail
    jmp success
