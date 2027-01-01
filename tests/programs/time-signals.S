.section .data
.align 8
time:
    .zero 16
delay:
    .quad 0, 1000000
action:
    .quad receive
    .zero 24
mask:
    .long 1 << 29
    .zero 12
received:
    .long 0

.section .text
.global _start
_start:
    # clock_gettime(CLOCK_MONOTONIC, time)
    mov $232, %eax
    mov $4, %edi
    lea time(%rip), %rsi
    syscall
    jc fail

    # gettimeofday(time, NULL)
    mov $116, %eax
    lea time(%rip), %rdi
    xor %esi, %esi
    syscall
    jc fail
    cmpq $0, time(%rip)
    je fail

    # nanosleep(delay, NULL)
    mov $240, %eax
    lea delay(%rip), %rdi
    syscall
    jc fail

    # sigaction(SIGUSR1, action, NULL)
    mov $416, %eax
    mov $30, %edi
    lea action(%rip), %rsi
    xor %edx, %edx
    syscall
    jc fail

    # sigprocmask(SIG_BLOCK, mask, NULL)
    mov $340, %eax
    mov $1, %edi
    lea mask(%rip), %rsi
    syscall
    jc fail

    # getpid()
    mov $20, %eax
    syscall
    jc fail
    mov %eax, %edi

    # kill(pid, SIGUSR1)
    mov $37, %eax
    mov $30, %esi
    syscall
    jc fail
    cmpl $0, received(%rip)
    jne fail

    # sigprocmask(SIG_UNBLOCK, mask, NULL)
    mov $340, %eax
    mov $2, %edi
    lea mask(%rip), %rsi
    syscall
    jc fail
    cmpl $30, received(%rip)
    jne fail

    xor %edi, %edi
    jmp exit
fail:
    mov $1, %edi
exit:
    # exit(status)
    mov $1, %eax
    syscall

receive:
    mov %edi, received(%rip)
    ret
