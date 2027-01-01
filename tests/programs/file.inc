.rodata
source: .asciz "source"

.include "check.inc"
    # open(source, O_RDWR | O_CREAT | O_EXCL, 0600)
    lea source(%rip), %rdi
    mov $0xa02, %esi
    mov $0600, %edx
    call_sys 5
    mov %eax, %r12d
