# FreeBSD treats binaries without an ABI version as legacy for mmap(0).
.section .note.tag,"a",@note
.balign 4
    .long 8, 4, 1 # NT_FREEBSD_ABI_TAG
    .asciz "FreeBSD"
    .long 1404000 # FreeBSD 14.4

.include "check.inc"

    # mmap(NULL, 0, 3, 0x1002, -1, 0)
    xor %edi, %edi
    xor %esi, %esi
    mov $3, %rdx
    mov $0x1002, %r10
    mov $-1, %r8
    xor %r9d, %r9d
    expect_error 477, 22 # EINVAL
    jmp success
