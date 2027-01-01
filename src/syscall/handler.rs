use std::{
    ffi::{c_int, c_void},
    sync::atomic::{AtomicU8, AtomicUsize, Ordering},
};

use anyhow::anyhow;
use nix::{
    libc::{
        self, REG_R8, REG_R9, REG_R10, REG_RAX, REG_RDI, REG_RDX, REG_RSI, siginfo_t, ucontext_t,
    },
    sys::signal::{SaFlags, SigAction, SigHandler, SigSet, Signal, sigaction},
    unistd::{SysconfVar, sysconf},
};
use rustix::thread::{SysCallUserDispatchFastSwitch, enable_syscall_user_dispatch};

use crate::syscall::{Syscall, dispatch::dispatch};

pub static SELECTOR: AtomicU8 = AtomicU8::new(0);

static REGION_START: AtomicUsize = AtomicUsize::new(0);
static REGION_SIZE: AtomicUsize = AtomicUsize::new(0);

const REGISTERS: [i32; 6] = [REG_RDI, REG_RSI, REG_RDX, REG_R10, REG_R8, REG_R9];

extern "C" fn handler(_signal: c_int, info: *mut siginfo_t, context: *mut c_void) {
    SELECTOR.store(
        SysCallUserDispatchFastSwitch::Allow as u8,
        Ordering::Relaxed,
    );

    let number = unsafe { (*info).si_syscall() } as u64;
    let mut args = [0; 6];

    let uc = unsafe { &mut *context.cast::<ucontext_t>() };

    for (index, reg) in REGISTERS.iter().enumerate() {
        args[index] = uc.uc_mcontext.gregs[*reg as usize] as u64;
    }

    let syscall = Syscall { number, args };

    let result = dispatch(syscall);

    let regs = &mut uc.uc_mcontext.gregs;

    match result {
        Ok(value) => {
            regs[REG_RAX as usize] = value.rax as i64;
            regs[libc::REG_EFL as usize] &= !1;

            if let Some(rdx) = value.rdx {
                regs[REG_RDX as usize] = rdx as i64;
            }
        }
        Err(errno) => {
            regs[REG_RAX as usize] = errno as i64;
            regs[libc::REG_EFL as usize] |= 1;
        }
    }

    SELECTOR.store(
        SysCallUserDispatchFastSwitch::Block as u8,
        Ordering::Relaxed,
    );
}

pub fn init_syscall_dispatch() -> anyhow::Result<()> {
    let sa = SigAction::new(
        SigHandler::SigAction(handler),
        SaFlags::SA_SIGINFO,
        SigSet::empty(),
    );

    unsafe {
        sigaction(Signal::SIGSYS, &sa)?;
    }

    let restorer = get_signal_restorer()?;

    let page_size =
        sysconf(SysconfVar::PAGE_SIZE)?.ok_or_else(|| anyhow!("Failed to get page size"))? as usize;

    let start = restorer & !(page_size - 1);

    REGION_START.store(start, Ordering::Relaxed);
    REGION_SIZE.store(page_size, Ordering::Release);

    enable_dispatch()?;
    Ok(())
}

// Linux resets syscall user dispatch in the child after fork.
pub fn enable_dispatch() -> rustix::io::Result<()> {
    let size = REGION_SIZE.load(Ordering::Acquire);
    let start = REGION_START.load(Ordering::Relaxed);
    let allowed_region = unsafe { std::slice::from_raw_parts(start as *const u8, size) };

    unsafe { enable_syscall_user_dispatch(&allowed_region, &SELECTOR) }
}

fn get_signal_restorer() -> anyhow::Result<usize> {
    let mut sa: libc::sigaction = unsafe { std::mem::zeroed() };

    let result = unsafe { libc::sigaction(libc::SIGSYS, std::ptr::null(), &mut sa) };

    if result == -1 {
        return Err(std::io::Error::last_os_error().into());
    }

    let restorer = sa
        .sa_restorer
        .ok_or_else(|| anyhow::anyhow!("Missing signal restorer"))?;

    Ok(restorer as usize)
}
