use std::{
    ffi::c_void,
    num::NonZeroUsize,
    ptr::NonNull,
    sync::atomic::{AtomicUsize, Ordering},
};

use anyhow::ensure;
use nix::sys::mman::{MapFlags, ProtFlags, mmap_anonymous, mprotect};

use crate::elf::AuxEntry;

pub const STACK_SIZE: usize = 8 * 1024 * 1024;

static ACTIVE_TOP: AtomicUsize = AtomicUsize::new(0);
static ACTIVE_SIZE: AtomicUsize = AtomicUsize::new(0);

pub fn active_top() -> usize {
    ACTIVE_TOP.load(Ordering::Relaxed)
}

pub fn active_size() -> usize {
    ACTIVE_SIZE.load(Ordering::Relaxed)
}

pub struct Stack {
    base: NonNull<c_void>,
    size: usize,
    guard_size: usize,
}

impl Stack {
    pub fn bottom(&self) -> usize {
        self.base.as_ptr() as usize + self.guard_size
    }

    pub fn top(&self) -> usize {
        self.base.as_ptr() as usize + self.size
    }

    pub fn size(&self) -> usize {
        self.size - self.guard_size
    }

    pub fn allocate(size: usize) -> anyhow::Result<Self> {
        let guard_size = crate::page_size() as usize;

        let base = unsafe {
            mmap_anonymous(
                None,
                NonZeroUsize::new(size + guard_size).unwrap(),
                ProtFlags::PROT_READ | ProtFlags::PROT_WRITE,
                MapFlags::MAP_PRIVATE | MapFlags::MAP_STACK,
            )?
        };

        let stack = Self {
            base,
            size: size + guard_size,
            guard_size,
        };

        stack.protect()?;

        ACTIVE_TOP.store(stack.top(), Ordering::Relaxed);
        ACTIVE_SIZE.store(stack.size(), Ordering::Relaxed);

        Ok(stack)
    }

    fn protect(&self) -> anyhow::Result<()> {
        unsafe {
            mprotect(self.base, self.guard_size, ProtFlags::PROT_NONE)?;
        }
        Ok(())
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        ACTIVE_TOP.store(0, Ordering::Relaxed);
        ACTIVE_SIZE.store(0, Ordering::Relaxed);

        unsafe {
            let _ = nix::sys::mman::munmap(self.base, self.size);
        }
    }
}

struct StackBuilder {
    bottom: usize,
    sp: usize,
}

impl StackBuilder {
    unsafe fn push_bytes(&mut self, data: &[u8]) -> anyhow::Result<usize> {
        let next = self
            .sp
            .checked_sub(data.len())
            .ok_or_else(|| anyhow::anyhow!("Stack overflow"))?;

        ensure!(next >= self.bottom, "Stack overflow");

        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), next as *mut u8, data.len());
        }

        self.sp = next;

        Ok(next)
    }

    unsafe fn push_str(&mut self, s: &str) -> anyhow::Result<usize> {
        ensure!(!s.contains('\0'), "Invalid string");

        unsafe {
            self.push_bytes(&[0])?;
            self.push_bytes(s.as_bytes())
        }
    }

    unsafe fn push_u64(&mut self, value: u64) -> anyhow::Result<usize> {
        unsafe { self.push_bytes(&value.to_le_bytes()) }
    }
}

pub unsafe fn build_initial_stack(
    stack: &Stack,
    args: &[&str],
    envs: &[&str],
    auxv: &[AuxEntry],
) -> anyhow::Result<usize> {
    let mut builder = StackBuilder {
        bottom: stack.bottom(),
        sp: stack.top(),
    };

    let mut argv = Vec::new();
    let mut envp = Vec::new();

    unsafe {
        for arg in args {
            argv.push(builder.push_str(arg)? as u64);
        }

        for env in envs {
            envp.push(builder.push_str(env)? as u64);
        }
    }

    // Build the metadata in ascending address order.
    let mut words = Vec::<u64>::new();

    words.push(argv.len() as u64);
    words.extend(argv);
    words.push(0);

    words.extend(envp);
    words.push(0);

    for entry in auxv {
        words.push(entry.a_type);
        words.push(entry.a_val);
    }

    // AT_NULL
    words.extend([0, 0]);

    // Align the final stack pointer to 16 bytes.
    let metadata_size = words.len() * 8;
    let padding = builder
        .sp
        .checked_sub(metadata_size)
        .ok_or_else(|| anyhow::anyhow!("Stack overflow"))?
        % 16;

    unsafe {
        builder.push_bytes(&vec![0; padding])?;

        for word in words.into_iter().rev() {
            builder.push_u64(word)?;
        }
    }

    Ok(builder.sp)
}
