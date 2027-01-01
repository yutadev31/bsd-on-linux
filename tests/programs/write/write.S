.rodata
message: .ascii "test"

.include "check.inc"

    # write(1, message, 4)
    mov $1, %edi
    lea message(%rip), %rsi
    mov $4, %edx
    call_sys 4
    expect 4

    jmp success
