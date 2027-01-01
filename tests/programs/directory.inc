.rodata
dot: .asciz "."

.include "check.inc"

    # open(dot, O_RDONLY | O_DIRECTORY)
    lea dot(%rip), %rdi
    mov $0x20000, %esi
    call_sys 5
    mov %eax, %r13d
