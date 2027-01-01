.include "check.inc"

    # sigaction(0, NULL, NULL)
    xor %edi, %edi
    xor %esi, %esi
    xor %edx, %edx
    expect_error 416, 22 # EINVAL
    jmp success
