.include "thread.inc"

    xor %edi, %edi
    jmp exit

child:
    # thr_self(rsp - 8)
    mov $432, %eax
    lea -8(%rsp), %rdi
    syscall
    jc fail
    mov -8(%rsp), %rax
    cmp child_tid(%rip), %rax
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
