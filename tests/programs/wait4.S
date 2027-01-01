.bss
status: .zero 4

.include "check.inc"

.include "child.inc"

child:
    mov $42, %edi
    jmp finish
