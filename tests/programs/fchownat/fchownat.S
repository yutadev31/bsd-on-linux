.bss
buffer: .zero 1024

.include "file.inc"

    # Use the caller's IDs so the test works without root.
    call_sys 24
    mov %eax, %r13d
    call_sys 47
    mov %eax, %r14d

    mov $-100, %edi # AT_FDCWD
    lea source(%rip), %rsi
    mov %r13d, %edx
    mov %r14d, %r10d
    xor %r8d, %r8d
    call_sys 491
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
