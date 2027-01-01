.include "file.inc"

    # open(source, O_RDWR | O_CREAT | O_EXCL, 0600)
    lea source(%rip), %rdi
    mov $0xa02, %esi
    mov $0600, %edx
    expect_error 5, 17 # EEXIST
    jmp success
