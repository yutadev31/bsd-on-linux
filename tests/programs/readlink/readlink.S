.rodata
file: .asciz "file"
symbol: .asciz "symbol"

.bss
buffer: .zero 1024

.include "directory.inc"

    # symlink(file, symbol)
    lea file(%rip), %rdi
    lea symbol(%rip), %rsi
    call_sys 57

    # readlink(symbol, buffer, 1024)
    lea symbol(%rip), %rdi
    lea buffer(%rip), %rsi
    mov $1024, %edx
    call_sys 58
    expect 4
    cmpl $0x656c6966, buffer(%rip)
    jne fail

    jmp success
