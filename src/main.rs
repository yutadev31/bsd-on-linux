use std::{
    ffi::{c_int, c_void},
    path::PathBuf,
    sync::atomic::{AtomicU8, Ordering},
};

use bsdonlinux::execute_elf;
use nix::{
    libc::{REG_RAX, siginfo_t, syscall, ucontext_t},
    sys::signal::{SaFlags, SigAction, SigHandler, SigSet, Signal, sigaction},
};
use rustix::thread::{SysCallUserDispatchFastSwitch, enable_syscall_user_dispatch};

static SELECTOR: AtomicU8 = AtomicU8::new(0);

static ALLOWED_REGION: [u8; 1] = [0];

extern "C" fn handler(_signal: c_int, info: *mut siginfo_t, context: *mut c_void) {
    SELECTOR.store(
        SysCallUserDispatchFastSwitch::Allow as u8,
        Ordering::Relaxed,
    );

    unsafe {
        let uc = &mut *context.cast::<ucontext_t>();
        uc.uc_mcontext.gregs[REG_RAX as usize] = 12345;
    }

    let captured_syscall = unsafe { (*info).si_syscall() };

    println!("{captured_syscall}");
}

fn main() -> anyhow::Result<()> {
    let path = PathBuf::from("./sysroot/rescue/echo");
    execute_elf(&path)?;
    return Ok(());

    let sa = SigAction::new(
        SigHandler::SigAction(handler),
        SaFlags::SA_SIGINFO,
        SigSet::empty(),
    );

    unsafe { sigaction(Signal::SIGSYS, &sa)? };

    unsafe { enable_syscall_user_dispatch(&ALLOWED_REGION, &SELECTOR)? };

    SELECTOR.store(
        SysCallUserDispatchFastSwitch::Block as u8,
        Ordering::Relaxed,
    );

    unsafe { syscall(1) };

    SELECTOR.store(
        SysCallUserDispatchFastSwitch::Allow as u8,
        Ordering::Relaxed,
    );

    Ok(())
}
