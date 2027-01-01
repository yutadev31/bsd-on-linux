.data
mib: .long 6, 3
length: .quad 4

.bss
buffer: .zero 32

.include "check.inc"
    # getppid()
    call_sys 39
    test %rax, %rax
    jle fail

    # getuid()
    call_sys 24
    mov %rax, %r12
    # geteuid()
    call_sys 25
    cmp %r12, %rax
    jne fail

    # getgid()
    call_sys 47
    mov %rax, %r12
    # getegid()
    call_sys 43
    cmp %r12, %rax
    jne fail

    # issetugid()
    call_sys 253
    expect 0

    # getrlimit(RLIMIT_STACK, buffer)
    mov $3, %edi
    lea buffer(%rip), %rsi
    call_sys 194
    cmpq $0, buffer(%rip)
    je fail

    # __sysctl(mib, 2, buffer, &length, NULL, 0)
    lea mib(%rip), %rdi
    mov $2, %esi
    lea buffer(%rip), %rdx
    lea length(%rip), %r10
    xor %r8d, %r8d
    xor %r9d, %r9d
    call_sys 202
    cmpl $0, buffer(%rip)
    jle fail

    # getrandom(buffer, 32, 0)
    lea buffer(%rip), %rdi
    mov $32, %esi
    xor %edx, %edx
    call_sys 563
    expect 32

    # mmap(NULL, 4096, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0)
    xor %edi, %edi
    mov $4096, %esi
    mov $3, %edx
    mov $0x1002, %r10d
    mov $-1, %r8
    xor %r9d, %r9d
    call_sys 477
    mov %rax, %r12
    movb $42, (%r12)

    # minherit(mapping, 4096, INHERIT_ZERO)
    mov %r12, %rdi
    mov $4096, %esi
    mov $3, %edx
    call_sys 250

    # fork()
    call_sys 2
    test %rax, %rax
    jz child

    # wait4(child_pid, buffer, 0, NULL)
    mov %rax, %rdi
    lea buffer(%rip), %rsi
    xor %edx, %edx
    xor %r10d, %r10d
    call_sys 7
    cmpl $0x2a00, buffer(%rip)
    jne fail

    # mprotect(mapping, 4096, PROT_READ)
    mov %r12, %rdi
    mov $4096, %esi
    mov $1, %edx
    call_sys 74
    cmpb $42, (%r12)
    jne fail

    # munmap(mapping, 4096)
    mov %r12, %rdi
    mov $4096, %esi
    call_sys 73
    jmp success

child:
    cmpb $0, (%r12)
    jne fail
    mov $42, %edi
    jmp finish
