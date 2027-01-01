.text
.global _start
_start:
    # thr_exit(NULL)
    xor %edi, %edi
    mov $431, %eax
    syscall
    ud2
