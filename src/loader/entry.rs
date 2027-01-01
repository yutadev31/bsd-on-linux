use std::arch::asm;

pub unsafe fn enter_elf(entry: usize, stack_pointer: usize) -> ! {
    unsafe {
        asm!(
            "mov rsp, {stack}",
            "xor rbp, rbp",
            "jmp {entry}",
            stack = in(reg) stack_pointer,
            entry = in(reg) entry,
            options(noreturn),
        );
    }
}
