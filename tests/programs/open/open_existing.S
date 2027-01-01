.include "check.inc"

    # open(argv[0], O_RDONLY)
    mov 8(%rdi), %rdi
    xor %esi, %esi
    call_sys 5

    # close(fd)
    close_fd %eax
    jmp success
