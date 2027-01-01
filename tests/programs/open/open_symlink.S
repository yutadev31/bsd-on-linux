.rodata
alias: .asciz "alias"

.include "file.inc"

    # symlink(source, alias)
    lea source(%rip), %rdi
    lea alias(%rip), %rsi
    call_sys 57

    # open(alias, O_RDONLY)
    lea alias(%rip), %rdi
    xor %esi, %esi
    call_sys 5

    # open(alias, O_RDONLY | O_NOFOLLOW)
    lea alias(%rip), %rdi
    mov $0x100, %esi
    expect_error 5, 31 # EMLINK

    # openat(AT_FDCWD, alias, O_RDONLY | O_NOFOLLOW)
    mov $-100, %rdi
    lea alias(%rip), %rsi
    mov $0x100, %edx
    expect_error 499, 31 # EMLINK
    jmp success
