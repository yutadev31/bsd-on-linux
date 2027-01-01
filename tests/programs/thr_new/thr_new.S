.include "thread.inc"

    xor %edi, %edi
    jmp exit

child:
    cmp $42, %rdi
    jne fail
    cmpq $123, %fs:0
    jne fail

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
