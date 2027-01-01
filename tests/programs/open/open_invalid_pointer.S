.include "check.inc"

    # open(NULL, 0)
    xor %edi, %edi
    xor %esi, %esi
    expect_error 5, 14 # EFAULT
    jmp success
