.bss
pipes: .zero 8

.include "check.inc"

    # pipe2(pipes, O_CLOEXEC)
    lea pipes(%rip), %rdi
    mov $0x100000, %esi
    call_sys 542
