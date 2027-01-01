.rodata
file: .asciz "file"
symbol: .asciz "symbol"
moved: .asciz "moved"

.include "directory.inc"

    # symlink(file, symbol)
    lea file(%rip), %rdi
    lea symbol(%rip), %rsi
    call_sys 57

    # rename(symbol, moved)
    lea symbol(%rip), %rdi
    lea moved(%rip), %rsi
    call_sys 128

    jmp success
