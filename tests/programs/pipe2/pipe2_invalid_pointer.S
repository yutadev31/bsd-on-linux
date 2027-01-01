.include "check.inc"

    # pipe2(NULL, 0)
    xor %edi, %edi
    xor %esi, %esi
    expect_error 542, 14 # EFAULT
    jmp success
