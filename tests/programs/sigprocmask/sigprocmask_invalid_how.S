.bss
mask: .zero 16

.include "check.inc"

    # sigprocmask(0, mask, NULL)
    xor %edi, %edi
    lea mask(%rip), %rsi
    xor %edx, %edx
    expect_error 340, 22 # EINVAL
    jmp success
