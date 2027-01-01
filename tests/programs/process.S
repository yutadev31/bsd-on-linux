.data
mib: .long 6, 3
length: .quad 4

.bss
buffer: .zero 32

.include "check.inc"
    call_sys 39
    test %rax, %rax
    jle fail

    call_sys 24
    mov %rax, %r12
    call_sys 25
    cmp %r12, %rax
    jne fail

    call_sys 47
    mov %rax, %r12
    call_sys 43
    cmp %r12, %rax
    jne fail

    call_sys 253
    expect 0

    mov $3, %edi
    lea buffer(%rip), %rsi
    call_sys 194
    cmpq $0, buffer(%rip)
    je fail

    lea mib(%rip), %rdi
    mov $2, %esi
    lea buffer(%rip), %rdx
    lea length(%rip), %r10
    xor %r8d, %r8d
    xor %r9d, %r9d
    call_sys 202
    cmpl $0, buffer(%rip)
    jle fail

    lea buffer(%rip), %rdi
    mov $32, %esi
    xor %edx, %edx
    call_sys 563
    expect 32

    xor %edi, %edi
    mov $4096, %esi
    mov $3, %edx
    mov $0x1002, %r10d
    mov $-1, %r8
    xor %r9d, %r9d
    call_sys 477
    mov %rax, %r12
    movb $42, (%r12)

    mov %r12, %rdi
    mov $4096, %esi
    mov $3, %edx
    call_sys 250

    call_sys 2
    test %rax, %rax
    jz child

    mov %rax, %rdi
    lea buffer(%rip), %rsi
    xor %edx, %edx
    xor %r10d, %r10d
    call_sys 7
    cmpl $0x2a00, buffer(%rip)
    jne fail

    mov %r12, %rdi
    mov $4096, %esi
    mov $1, %edx
    call_sys 74
    cmpb $42, (%r12)
    jne fail

    mov %r12, %rdi
    mov $4096, %esi
    call_sys 73
    jmp success

child:
    cmpb $0, (%r12)
    jne fail
    mov $42, %edi
    jmp finish
