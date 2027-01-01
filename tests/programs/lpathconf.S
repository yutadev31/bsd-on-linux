.rodata
file: .asciz "file"
symbol: .asciz "symbol"

.include "directory.inc"

    # symlink(file, symbol)
    lea file(%rip), %rdi
    lea symbol(%rip), %rsi
    call_sys 57

    # lpathconf(symbol, _PC_ACL_NFS4)
    lea symbol(%rip), %rdi
    mov $64, %esi
    call_sys 513

    jmp success
