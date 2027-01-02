# BSD on Linux

A compatibility layer for running FreeBSD binaries on Linux.

> [!NOTE]
> This project is still in its early stages of development.

## Overview

BSD on Linux is a user-space compatibility layer designed to run FreeBSD binaries on Linux by translating operating system interactions at runtime.

It aims to provide binary compatibility with FreeBSD without requiring virtualization, CPU emulation, kernel modifications, or recompilation of FreeBSD applications.

## Status

BSD on Linux is currently in an early stage of development and supports only a limited subset of FreeBSD binaries.

### Binary Requirements

Currently, binaries must meet the following requirements:

- **Architecture:** x86_64 (AMD64)
- **ELF class:** ELF64 (64-bit)
- **Byte order:** Little-endian
- **OS ABI:** FreeBSD (`ELFOSABI_FREEBSD`)
- **ELF type:** Executable (`ET_EXEC`) or position-independent executable (`ET_DYN`)
- **Linking:** Static executables and initial support for `PT_INTERP`. Run from the directory containing `sysroot`. The interpreter is loaded from `sysroot` and searches `sysroot/lib` and `sysroot/usr/lib`. Shared library loading supports file-backed `mmap` and assumes no verification policy for `O_VERIFY`.
- **Program headers:** Without `PT_PHDR`, a `PT_LOAD` segment must contain the entire program header table.

Only a limited subset of FreeBSD system calls is currently implemented. Binaries that meet the above requirements are not guaranteed to run correctly.

## How It Works

BSD on Linux runs FreeBSD binaries directly on Linux without CPU emulation or virtualization.

It works by:

1. Loading the FreeBSD ELF executable into memory.
2. Preparing the initial stack and execution environment according to the FreeBSD ABI.
3. Intercepting system calls using Linux's Syscall User Dispatch mechanism.
4. Translating or emulating FreeBSD system calls using Linux kernel interfaces.
5. Returning results and error codes according to the FreeBSD ABI.

This approach allows native execution of FreeBSD machine code while providing a user-space compatibility layer for operating system interactions.

## Differential testing

See the [differential testing guide](docs/differential-testing.md).

## License

BSD on Linux is licensed under the [MIT License](LICENSE.txt).
