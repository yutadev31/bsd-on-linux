.data
first: .zero 2
second: .zero 3
vectors: .quad first, 2, second, 3
payload: .ascii "abcd"

.include "pipe.inc"

    # write(pipes[1], payload, 4)
    mov pipes+4(%rip), %edi
    lea payload(%rip), %rsi
    mov $4, %edx
    call_sys 4
    expect 4

    # readv(pipes[0], vectors, 2)
    mov pipes(%rip), %edi
    lea vectors(%rip), %rsi
    mov $2, %edx
    call_sys 120
    expect 4
    cmpw $0x6261, first(%rip)
    jne fail
    cmpw $0x6463, second(%rip)
    jne fail

    jmp success
