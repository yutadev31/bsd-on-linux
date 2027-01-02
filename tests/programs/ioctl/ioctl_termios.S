.bss
settings: .zero 44

.include "check.inc"

    call get_settings
    # Toggle ECHO in c_lflag.
    xorl $8, settings+12(%rip)
    mov settings+12(%rip), %r12d

    # TIOCSETA
    # ioctl(0, TIOCSETA, settings)
    xor %edi, %edi
    mov $0x802c7414, %esi
    lea settings(%rip), %rdx
    call_sys 54

    call get_settings
    cmp %r12d, settings+12(%rip)
    jne fail
    jmp success

get_settings:
    # TIOCGETA
    # ioctl(0, TIOCGETA, settings)
    xor %edi, %edi
    mov $0x402c7413, %esi
    lea settings(%rip), %rdx
    call_sys 54
    ret
