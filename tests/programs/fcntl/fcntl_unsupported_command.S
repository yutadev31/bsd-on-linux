.rodata
file: .asciz "file"

.data
old_lock:
    .quad 0, 0
    .long 0
    .short 1, 0

.include "check.inc"

    lea file(%rip), %rdi
    mov $0xa02, %esi
    mov $0600, %edx
    call_sys 5

    # F_OGETLK is unsupported by BSD on Linux.
    mov %eax, %edi
    mov $7, %esi
    lea old_lock(%rip), %rdx
    expect_error 92, 45
    jmp success
