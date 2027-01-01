.include "thread.inc"

    xor %edi, %edi
    jmp exit

child:
    # thr_exit(done)
    mov $431, %eax
    lea done(%rip), %rdi
    syscall
fail:
    mov $1, %edi
exit:
    # exit(status)
    mov $1, %eax
    syscall
