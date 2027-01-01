.bss
status: .zero 4

.text
.macro wait_for_child expected
    # wait4(child_pid, status, 0, NULL)
    mov %rax, %rdi
    lea status(%rip), %rsi
    xor %edx, %edx
    xor %r10d, %r10d
    call_sys 7
    cmpl $\expected, status(%rip)
    jne fail
    jmp success
.endm

.macro fork_child
    # fork()
    call_sys 2
    test %rax, %rax
    jz child
.endm
