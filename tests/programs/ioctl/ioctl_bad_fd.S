.include "check.inc"

    # ioctl(-1, 0x4004667f, NULL)
    mov $-1, %rdi
    mov $0x4004667f, %rsi
    xor %edx, %edx
    expect_error 54, 9 # EBADF
    jmp success
