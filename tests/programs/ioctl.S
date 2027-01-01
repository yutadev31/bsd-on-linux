.data
source: .ascii "sou"
target: .ascii "tar"
vectors: .quad source, 3, target, 3
buffer: .zero 6

.include "pipe.inc"

    # writev(pipes[1], vectors, 2)
    mov pipes+4(%rip), %edi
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

    jmp success
