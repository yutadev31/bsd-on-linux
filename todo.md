# Known issues

- [ ] Support the legacy `fcntl(F_OGETLK)` command. BSD on Linux returns
  `EOPNOTSUPP`, so the [fcntl_ogetlk test](tests/programs/fcntl/fcntl_ogetlk.S)
  fails. FreeBSD 15.2 succeeds and sets `l_type` to `F_UNLCK` when no lock conflicts.
