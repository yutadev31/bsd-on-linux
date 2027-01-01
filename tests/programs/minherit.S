.bss
status: .zero 4

.include "mapping.inc"

    # minherit(mapping, 4096, INHERIT_ZERO)
    mov %r12, %rdi
    mov $4096, %esi
    mov $3, %edx
    call_sys 250

.include "child.inc"

child:
    cmpb $0, (%r12)
    jne fail
    mov $42, %edi
    jmp finish
