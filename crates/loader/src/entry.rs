use std::arch::asm;

pub unsafe fn enter_elf(entry: usize, stack_pointer: usize) -> ! {
    unsafe {
        asm!(
            "mov rsp, {stack}",
            "mov rdi, rsp",
            "sub rsp, 8",
            "xor esi, esi",
            "xor rbp, rbp",
            "jmp rax",
            stack = in(reg) stack_pointer,
            in("rax") entry,
            options(noreturn),
        );
    }
}
