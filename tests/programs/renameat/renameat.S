.rodata
file: .asciz "file"
symbol: .asciz "symbol"
moved: .asciz "moved"

.include "directory.inc"

    # symlink(file, symbol)
    lea file(%rip), %rdi
    lea symbol(%rip), %rsi
    call_sys 57

    # renameat(dir_fd, symbol, dir_fd, moved)
    mov %r13d, %edi
    lea symbol(%rip), %rsi
    mov %r13d, %edx
    lea moved(%rip), %r10
    call_sys 501

    jmp success
