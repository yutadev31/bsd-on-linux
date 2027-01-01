.data
target: .asciz "target"
buffer: .zero 4

.include "file.inc"

    # pwrite(source_fd, source, 6, 0)
    mov %r12d, %edi
    lea source(%rip), %rsi
    mov $6, %edx
    xor %r10d, %r10d
    call_sys 476
    expect 6

    # open(target, O_RDWR | O_CREAT | O_EXCL, 0600)
    lea target(%rip), %rdi
    mov $0xa02, %esi
    mov $0600, %edx
    call_sys 5
    mov %eax, %r13d

    # copy_file_range(source_fd, NULL, target_fd, NULL, 3, 0)
    mov %r12d, %edi
    xor %esi, %esi
    mov %r13d, %edx
    xor %r10d, %r10d
    mov $3, %r8d
    xor %r9d, %r9d
    call_sys 569
    expect 3

    # pread(target_fd, buffer, 4, 0)
    mov %r13d, %edi
    lea buffer(%rip), %rsi
    mov $4, %edx
    xor %r10d, %r10d
    call_sys 475
    expect 3
    cmpl $0x00756f73, buffer(%rip)
    jne fail

    jmp success
