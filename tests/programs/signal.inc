.data
action:
    .quad receive
    .zero 24
mask:
    .long 1 << 29
    .zero 12
received:
    .long 0

.text
receive:
    mov %edi, received(%rip)
    ret

.include "check.inc"

    # sigaction(SIGUSR1, action, NULL)
    mov $416, %eax
    mov $30, %edi
    lea action(%rip), %rsi
    xor %edx, %edx
    syscall
    jc fail
