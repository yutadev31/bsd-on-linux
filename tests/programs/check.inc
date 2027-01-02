.macro call_sys number
    mov $\number, %eax
    syscall
    jc fail
.endm

.macro expect value
    cmp $\value, %rax
    jne fail
.endm

.macro expect_error number, errno
    mov $\number, %eax
    syscall
    jnc fail
    cmp $\errno, %eax
    jne fail
.endm

.macro close_fd fd

    # close(\fd)
    mov \fd, %edi
    call_sys 6
.endm

.text
fail:
.ifdef use_failure_register
    mov %r13d, %edi
.else
    mov $1, %edi
.endif
    jmp finish
success:
    xor %edi, %edi
finish:
    # exit(status)
    mov $1, %eax
    syscall
    ud2

.global _start
_start:
.ifdef use_failure_register
    mov $1, %r13d
.endif
