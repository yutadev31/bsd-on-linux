.rodata
file: .asciz "file"
symbol: .asciz "symbol"

.include "directory.inc"

    # symlinkat(file, dir_fd, symbol)
    lea file(%rip), %rdi
    mov %r13d, %esi
    lea symbol(%rip), %rdx
    call_sys 502

    jmp success
