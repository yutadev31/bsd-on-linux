.include "check.inc"

.data
action:
    .quad receive
    .long 65    # SA_ONSTACK | SA_SIGINFO
    .zero 20
stack:
    .quad bottom, 65536
    .zero 8

.bss
.align 16
bottom: .zero 65536
top:
previous: .zero 24
received: .zero 4

.text
    # sigaltstack(stack, previous)
    lea stack(%rip), %rdi
    lea previous(%rip), %rsi
    call_sys 53
    # The alternate stack was initially disabled.
    cmpl $2, previous+16(%rip)
    jne fail

    # sigaction(SIGUSR1, action, NULL)
    mov $30, %edi
    lea action(%rip), %rsi
    xor %edx, %edx
    call_sys 416

    # getpid()
    call_sys 20

    # kill(pid, SIGUSR1)
    mov %eax, %edi
    mov $30, %esi
    xor %ebx, %ebx
    call_sys 37
    expect 0
    cmp $42, %ebx
    jne fail
    cmpl $30, received(%rip)
    jne fail

    # sigaltstack(NULL, previous)
    xor %edi, %edi
    lea previous(%rip), %rsi
    call_sys 53
    cmpl $0, previous+16(%rip)
    jne fail
    cmpq $65536, previous+8(%rip)
    jne fail

    # sigreturn(NULL) fails with EFAULT.
    xor %edi, %edi
    expect_error 417, 14
    jmp success

receive:
    cmp $30, %edi
    jne fail
    cmp %edi, (%rsi)
    jne fail
    # The handler runs within the alternate stack.
    lea bottom(%rip), %rax
    cmp %rax, %rsp
    jb fail
    lea top(%rip), %rax
    cmp %rax, %rsp
    jae fail

    mov %edi, received(%rip)
    mov %rdx, %rbx

    # sigaltstack(NULL, previous)
    xor %edi, %edi
    lea previous(%rip), %rsi
    call_sys 53
    # SS_ONSTACK is set while the handler runs.
    cmpl $1, previous+16(%rip)
    jne fail

    # Set mc_rbx in the FreeBSD ucontext and resume at the interrupted PC.
    movq $42, 80(%rbx)

    # sigreturn(context)
    mov %rbx, %rdi
    call_sys 417
    jmp fail
