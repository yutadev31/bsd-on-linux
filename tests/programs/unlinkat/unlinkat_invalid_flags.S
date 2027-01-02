.rodata
file: .asciz "file"

.include "directory.inc"

    mov %r13d, %edi
    lea file(%rip), %rsi
    mov $0xa02, %edx
    mov $0600, %r10d
    call_sys 499

    mov %r13d, %edi
    lea file(%rip), %rsi
    mov $0x40000000, %edx
    expect_error 503, 22

    mov %r13d, %edi
    lea file(%rip), %rsi
    xor %edx, %edx
    call_sys 503
    jmp success
