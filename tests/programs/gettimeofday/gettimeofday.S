.bss
time: .zero 16

.include "check.inc"

    # gettimeofday(time, NULL)
    mov $116, %eax
    lea time(%rip), %rdi
    xor %esi, %esi
    syscall
    jc fail
    cmpq $0, time(%rip)
    je fail

    jmp success
