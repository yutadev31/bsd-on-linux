.include "check.inc"

    # thr_self(NULL)
    xor %edi, %edi
    expect_error 432, 14 # EFAULT
    jmp success
