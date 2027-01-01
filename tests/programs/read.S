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
