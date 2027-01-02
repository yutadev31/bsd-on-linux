.data
enabled: .long 1
length: .long 4

.bss
value: .zero 4

.include "check.inc"

    mov $2, %edi
    mov $1, %esi
    xor %edx, %edx
    call_sys 97
    mov %eax, %r12d

    # Set and read back SOL_SOCKET / SO_KEEPALIVE.
    mov %r12d, %edi
    mov $0xffff, %esi
    mov $8, %edx
    lea enabled(%rip), %r10
    mov $4, %r8d
    call_sys 105
    expect 0

    mov %r12d, %edi
    mov $0xffff, %esi
    mov $8, %edx
    lea value(%rip), %r10
    lea length(%rip), %r8
    call_sys 118
    expect 0
    cmpl $4, length(%rip)
    jne fail
    cmpl $8, value(%rip)
    jne fail

    close_fd %r12d
    jmp success
