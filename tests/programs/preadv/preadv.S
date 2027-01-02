.data
first: .ascii "ab"
second: .ascii "cd"
vectors: .quad first, 2, second, 2

.include "file.inc"

    # pwritev(source_fd, vectors, 2, 0x100000001)
    mov %r12d, %edi
    lea vectors(%rip), %rsi
    mov $2, %edx
    movabs $0x100000001, %r10
    call_sys 290
    expect 4

    movw $0, first(%rip)
    movw $0, second(%rip)

    # preadv(source_fd, vectors, 2, 0x100000001)
    mov %r12d, %edi
    lea vectors(%rip), %rsi
    mov $2, %edx
    movabs $0x100000001, %r10
    call_sys 289
    expect 4
    cmpw $0x6261, first(%rip)
    jne fail
    cmpw $0x6463, second(%rip)
    jne fail

    # lseek(source_fd, 0, SEEK_CUR)
    mov %r12d, %edi
    xor %esi, %esi
    mov $1, %edx
    call_sys 478
    expect 0

    # preadv(source_fd, vectors, 2, -1)
    mov %r12d, %edi
    lea vectors(%rip), %rsi
    mov $2, %edx
    mov $-1, %r10
    expect_error 289, 22 # EINVAL

    # pwritev(source_fd, vectors, 2, -1)
    mov %r12d, %edi
    lea vectors(%rip), %rsi
    mov $2, %edx
    mov $-1, %r10
    expect_error 290, 22 # EINVAL

    jmp success
