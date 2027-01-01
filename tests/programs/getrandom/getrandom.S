.bss
buffer: .zero 32

.include "check.inc"

    # getrandom(buffer, 32, 0)
    lea buffer(%rip), %rdi
    mov $32, %esi
    xor %edx, %edx
    call_sys 563
    expect 32

    jmp success
