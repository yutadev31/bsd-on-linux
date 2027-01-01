.bss
buffer: .zero 16

.include "check.inc"

    # getrlimit(RLIMIT_STACK, buffer)
    mov $3, %edi
    lea buffer(%rip), %rsi
    call_sys 194
    cmpq $0, buffer(%rip)
    je fail

    jmp success
