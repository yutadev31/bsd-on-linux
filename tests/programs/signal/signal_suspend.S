.include "signal.inc"

.bss
empty: .zero 16
previous: .zero 16

.text
    # sigprocmask(SIG_BLOCK, mask, NULL)
    mov $1, %edi
    lea mask(%rip), %rsi
    xor %edx, %edx
    call_sys 340

    # getpid()
    call_sys 20

    # kill(pid, SIGUSR1)
    mov %eax, %edi
    mov $30, %esi
    call_sys 37

    # sigsuspend(empty) delivers SIGUSR1 and returns EINTR.
    lea empty(%rip), %rdi
    expect_error 341, 4
    cmpl $30, received(%rip)
    jne fail

    # sigprocmask(0, NULL, previous)
    xor %edi, %edi
    xor %esi, %esi
    lea previous(%rip), %rdx
    call_sys 340
    # sigsuspend restored the original mask.
    cmpl $(1 << 29), previous(%rip)
    jne fail
    jmp success
