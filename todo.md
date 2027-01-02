# Known issues

- [ ] Preserve `MSG_WAITALL` in `recvmsg` output flags. In `tests/programs/socket/socketpair.S`, FreeBSD 15.2 returns `msg_flags = 0x40` while BSD on Linux returns `0`.
- [ ] Return the FreeBSD option bit for enabled `SO_KEEPALIVE` in `getsockopt`. In `tests/programs/socket/setsockopt.S`, FreeBSD 15.2 returns `8` while BSD on Linux returns `1`.
