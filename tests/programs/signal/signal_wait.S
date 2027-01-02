.include "signal.inc"

.bss
pending: .zero 16
signo: .zero 4
info: .zero 80
timeout: .zero 16

.text
    # sigprocmask(SIG_BLOCK, mask, NULL)
    mov $1, %edi
    lea mask(%rip), %rsi
    xor %edx, %edx
    call_sys 340

    call send

    # sigpending(pending)
    lea pending(%rip), %rdi
    call_sys 343
    cmpl $(1 << 29), pending(%rip)
    jne fail

    # sigwait(mask, signo)
    lea mask(%rip), %rdi
    lea signo(%rip), %rsi
    call_sys 429
    expect 0
    cmpl $30, signo(%rip)
    jne fail

    # sigpending(pending)
    lea pending(%rip), %rdi
    call_sys 343
    # sigwait consumed the pending signal.
    cmpl $0, pending(%rip)
    jne fail

    call send

    # sigtimedwait(mask, info, timeout)
    lea mask(%rip), %rdi
    lea info(%rip), %rsi
    lea timeout(%rip), %rdx
    call_sys 345
    expect 30
    cmpl $30, info(%rip)
    jne fail
    # si_code is SI_USER.
    cmpl $0x10001, info+8(%rip)
    jne fail

    # getpid()
    call_sys 20
    # si_pid identifies the sender.
    cmp %eax, info+12(%rip)
    jne fail

    # sigtimedwait(mask, NULL, timeout) fails with EAGAIN.
    lea mask(%rip), %rdi
    xor %esi, %esi
    lea timeout(%rip), %rdx
    expect_error 345, 35

    # sigwait(NULL, ...) returns EFAULT directly.
    xor %edi, %edi
    call_sys 429
    expect 14
    jmp success

send:
    # getpid()
    call_sys 20

    # kill(pid, SIGUSR1)
    mov %eax, %edi
    mov $30, %esi
    call_sys 37
    ret
