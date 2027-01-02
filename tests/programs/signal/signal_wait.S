.include "signal.inc"

.bss
pending: .zero 16
signo: .zero 4
info: .zero 80
timeout: .zero 16

.text
    # Block SIGUSR1 and queue it twice, consuming each delivery separately.
    mov $1, %edi
    lea mask(%rip), %rsi
    xor %edx, %edx
    call_sys 340

    call send
    lea pending(%rip), %rdi
    call_sys 343
    cmpl $(1 << 29), pending(%rip)
    jne fail

    lea mask(%rip), %rdi
    lea signo(%rip), %rsi
    call_sys 429
    expect 0
    cmpl $30, signo(%rip)
    jne fail

    lea pending(%rip), %rdi
    call_sys 343
    cmpl $0, pending(%rip)
    jne fail

    call send
    lea mask(%rip), %rdi
    lea info(%rip), %rsi
    lea timeout(%rip), %rdx
    call_sys 345
    expect 30
    cmpl $30, info(%rip)
    jne fail
    cmpl $0x10001, info+8(%rip)
    jne fail
    call_sys 20
    cmp %eax, info+12(%rip)
    jne fail

    lea mask(%rip), %rdi
    xor %esi, %esi
    lea timeout(%rip), %rdx
    expect_error 345, 35

    xor %edi, %edi
    call_sys 429
    expect 14
    jmp success

send:
    call_sys 20
    mov %eax, %edi
    mov $30, %esi
    call_sys 37
    ret
