.data
delay: .quad 0, 1000000000

.include "check.inc"

    # nanosleep(delay, NULL)
    lea delay(%rip), %rdi
    xor %esi, %esi
    expect_error 240, 22 # EINVAL
    jmp success
