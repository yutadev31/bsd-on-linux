.bss
buffer: .zero 1024

.include "check.inc"

    # __getcwd(buffer, 1024)
    lea buffer(%rip), %rdi
    mov $1024, %esi
    call_sys 326
    cmpb $'/', buffer(%rip)
    jne fail

    jmp success
