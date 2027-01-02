.data
action:
    .quad receive
    .zero 24
received:
    .long 0

.text
receive:
    mov %edi, received(%rip)
    ret

.include "check.inc"

    # sigaction(SIGINFO, action, NULL)
    mov $29, %edi
    lea action(%rip), %rsi
    xor %edx, %edx
    call_sys 416

    # getpid()
    call_sys 20

    # kill(pid, SIGINFO)
    mov %eax, %edi
    mov $29, %esi
    call_sys 37
    cmpl $29, received(%rip)
    jne fail
    jmp success
