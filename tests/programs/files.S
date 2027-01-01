.data
source: .asciz "source"
target: .asciz "target"
vectors: .quad source, 3, target, 3

.bss
buffer: .zero 256
pipes: .zero 8

.include "check.inc"
    # open(source, O_RDWR | O_CREAT | O_EXCL, 0600)
    lea source(%rip), %rdi
    mov $0xa02, %esi
    mov $0600, %edx
    call_sys 5
    mov %eax, %r12d

    # pwrite(source_fd, source, 6, 0)
    mov %r12d, %edi
    lea source(%rip), %rsi
    mov $6, %edx
    xor %r10d, %r10d
    call_sys 476
    expect 6

    # ftruncate(source_fd, 3)
    mov %r12d, %edi
    mov $3, %esi
    call_sys 480

    # fstat(source_fd, buffer)
    mov %r12d, %edi
    lea buffer(%rip), %rsi
    call_sys 551
    cmpq $3, buffer+112(%rip)
    jne fail

    # lseek(source_fd, 0, SEEK_SET)
    mov %r12d, %edi
    xor %esi, %esi
    xor %edx, %edx
    call_sys 478
    expect 0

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

    # close(source_fd)
    close_fd %r12d

    # close(target_fd)
    close_fd %r13d

    # pipe2(pipes, O_CLOEXEC)
    lea pipes(%rip), %rdi
    mov $0x100000, %esi
    call_sys 542

    # fcntl(pipes[0], F_GETFD)
    mov pipes(%rip), %edi
    mov $1, %esi
    call_sys 92
    expect 1

    # dup(pipes[0])
    mov pipes(%rip), %edi
    call_sys 41
    mov %eax, %r12d

    # dup2(pipes[1], duplicate_fd)
    mov pipes+4(%rip), %edi
    mov %r12d, %esi
    call_sys 90
    cmp %r12, %rax
    jne fail

    # writev(duplicate_fd, vectors, 2)
    mov %r12d, %edi
    lea vectors(%rip), %rsi
    mov $2, %edx
    call_sys 121
    expect 6

    # ioctl(pipes[0], FIONREAD, buffer)
    mov pipes(%rip), %edi
    mov $0x4004667f, %esi
    lea buffer(%rip), %rdx
    call_sys 54
    cmpl $6, buffer(%rip)
    jne fail

    # read(pipes[0], buffer, 6)
    mov pipes(%rip), %edi
    lea buffer(%rip), %rsi
    mov $6, %edx
    call_sys 3
    expect 6
    cmpl $0x74756f73, buffer(%rip)
    jne fail
    cmpw $0x7261, buffer+4(%rip)
    jne fail
    jmp success
