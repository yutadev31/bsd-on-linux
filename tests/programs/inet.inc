.data
address: .byte 16, 2, 0, 0, 127, 0, 0, 1
    .zero 8
length: .long 16

.bss
peer: .zero 16

.macro check_address buffer
    cmpl $16, length(%rip)
    jne fail
    cmpw $0x0210, \buffer(%rip)
    jne fail
    cmpw $0, \buffer+2(%rip)
    je fail
    cmpl $0x0100007f, \buffer+4(%rip)
    jne fail
.endm

.include "check.inc"

    # socket(AF_INET, kind, 0)
    mov $2, %edi
    mov $kind, %esi
    xor %edx, %edx
    call_sys 97
    mov %eax, %r12d

    # bind(server, &address, 16)
    mov %r12d, %edi
    lea address(%rip), %rsi
    mov $16, %edx
    call_sys 104
    expect 0

    # getsockname(server, &address, &length)
    mov %r12d, %edi
    lea address(%rip), %rsi
    lea length(%rip), %rdx
    call_sys 32
    expect 0
    check_address address

    # socket(AF_INET, kind, 0)
    mov $2, %edi
    mov $kind, %esi
    xor %edx, %edx
    call_sys 97
    mov %eax, %r13d
