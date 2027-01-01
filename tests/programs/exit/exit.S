.text
.global _start
_start:
    # exit(0)
    mov $1, %eax
    xor %edi, %edi
    syscall
