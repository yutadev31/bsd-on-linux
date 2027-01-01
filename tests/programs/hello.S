.section .rodata
message:
    .ascii "Hello from FreeBSD!\n"
.set message_len, . - message

.section .text
.global _start

_start:
    # write(1, message, message_len)
    mov $4, %rax
    mov $1, %rdi
    lea message(%rip), %rsi
    mov $message_len, %rdx
    syscall

    # exit(0)
    mov $1, %rax
    xor %rdi, %rdi
    syscall
