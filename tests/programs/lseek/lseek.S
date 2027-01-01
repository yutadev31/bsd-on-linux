.include "file.inc"

    # lseek(source_fd, 3, SEEK_SET)
    mov %r12d, %edi
    mov $3, %esi
    xor %edx, %edx
    call_sys 478
    expect 3

    jmp success
