.rodata
file: .asciz "file"
symbol: .asciz "symbol"

.include "directory.inc"

    # symlink(file, symbol)
    lea file(%rip), %rdi
    lea symbol(%rip), %rsi
    call_sys 57

    jmp success
