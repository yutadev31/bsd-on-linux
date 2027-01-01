# Known issues

- [ ] Implement `lpathconf` for the `_PC_ACL_NFS4` query used by `ls -l`.

  Run `cargo run ./sysroot/rescue/ls -lUT Cargo.toml` to reproduce the issue.
  The command prints `ls: Cargo.toml: Function not implemented` to stderr,
  displays the file and its creation time, and exits with status 0.

  When `ls` checks whether the file supports NFSv4 ACLs, the unimplemented
  `lpathconf` syscall (513) returns `ENOSYS` for `_PC_ACL_NFS4` (64).
