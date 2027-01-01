.data
mib: .long 6, 3
length: .quad 4
buffer: .zero 4

.include "check.inc"

    # __sysctl(mib, 2, buffer, &length, NULL, 0)
    lea mib(%rip), %rdi
    mov $2, %esi
    lea buffer(%rip), %rdx
    lea length(%rip), %r10
    xor %r8d, %r8d
    xor %r9d, %r9d
    call_sys 202
    cmpl $0, buffer(%rip)
    jle fail

    jmp success
