.include "child.inc"
.include "check.inc"

    # Map two private anonymous pages.
    # mmap(NULL, 8192, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0)
    xor %edi, %edi
    mov $8192, %esi
    mov $3, %edx
    mov $0x1002, %r10d
    mov $-1, %r8
    xor %r9d, %r9d
    call_sys 477
    mov %rax, %r12
    movb $42, (%r12)
    movb $42, 4096(%r12)

    # The unaligned range touches both pages.
    # minherit(base + 1, 4096, INHERIT_ZERO)
    lea 1(%r12), %rdi
    mov $4096, %esi
    mov $3, %edx
    call_sys 250

    fork_child
    wait_for_child 0x2a00

child:
    cmpb $0, (%r12)
    jne fail
    cmpb $0, 4096(%r12)
    jne fail
    mov $42, %edi
    jmp finish
