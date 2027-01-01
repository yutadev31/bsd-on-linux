.bss
params: .zero 104

.include "check.inc"

    # thr_new(params, 1)
    lea params(%rip), %rdi
    mov $1, %rsi
    expect_error 455, 22 # EINVAL
    jmp success
