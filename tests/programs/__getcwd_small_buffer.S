.bss
buffer: .zero 1

.include "check.inc"

    # __getcwd(buffer, 1)
    lea buffer(%rip), %rdi
    mov $1, %rsi
    expect_error 326, 34 # ERANGE
    jmp success
