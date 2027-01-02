.include "signal.inc"

.bss
empty: .zero 16
previous: .zero 16

.text
    mov $1, %edi
    lea mask(%rip), %rsi
    xor %edx, %edx
    call_sys 340

    call_sys 20
    mov %eax, %edi
    mov $30, %esi
    call_sys 37

    lea empty(%rip), %rdi
    expect_error 341, 4
    cmpl $30, received(%rip)
    jne fail

    xor %edi, %edi
    xor %esi, %esi
    lea previous(%rip), %rdx
    call_sys 340
    cmpl $(1 << 29), previous(%rip)
    jne fail
    jmp success
