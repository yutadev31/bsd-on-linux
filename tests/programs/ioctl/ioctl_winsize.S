.data
size: .short 37, 91, 0, 0

.bss
result: .zero 8

.include "check.inc"

    # TIOCSWINSZ on the test terminal.
    # ioctl(0, TIOCSWINSZ, size)
    xor %edi, %edi
    mov $0x80087467, %esi
    lea size(%rip), %rdx
    call_sys 54

    # TIOCGWINSZ
    # ioctl(0, TIOCGWINSZ, result)
    xor %edi, %edi
    mov $0x40087468, %esi
    lea result(%rip), %rdx
    call_sys 54
    mov size(%rip), %rax
    cmp %rax, result(%rip)
    jne fail
    jmp success
