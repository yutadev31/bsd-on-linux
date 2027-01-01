.include "check.inc"

    # copy_file_range(-1, NULL, -1, NULL, 1, 1)
    mov $-1, %rdi
    xor %esi, %esi
    mov $-1, %rdx
    xor %r10d, %r10d
    mov $1, %r8
    mov $1, %r9
    expect_error 569, 22 # EINVAL
    jmp success
