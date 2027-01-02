.bss
buffer: .zero 1024

.include "file.inc"

    # Use the caller's IDs so the test works without root.
    # getuid()
    call_sys 24

    # getgid()
    mov %eax, %r13d
    call_sys 47
    mov %eax, %r14d

    # chown(source, uid, gid)
    lea source(%rip), %rdi
    mov %r13d, %esi
    mov %r14d, %edx
    call_sys 16
    expect 0

    # fstat(fd, buffer)
    mov %r12d, %edi
    lea buffer(%rip), %rsi
    call_sys 551
    cmp %r13d, buffer+28(%rip)
    jne fail
    cmp %r14d, buffer+32(%rip)
    jne fail
    jmp success
