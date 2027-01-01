.include "check.inc"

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
