# Differential testing

From the repository root, run:

```sh
nix develop
python3 scripts/differential.py
```

On first use the runner downloads the FreeBSD 15.2 amd64 BASIC-CLOUDINIT UFS image, checks the archive against the official SHA256 checksum and caches the extracted disk at `target/freebsd-cloud-15.2-RELEASE.img`. You can also download it separately with `python3 scripts/download_freebsd.py`.

The runner starts a temporary QEMU snapshot, provisions a test user with a fresh SSH key and waits for SSH on localhost port 2222. Use `-p` to select another port. QEMU stops when the runner exits.

The runner builds the programs in `tests/programs`, sends each binary over SSH and runs the same bytes locally. Both runs use `./program ./program` in a fresh directory so the execve test can reexecute itself. The runner compares stdout and stderr byte for byte and compares exit statuses, using 128 + signal number for local signal termination. Differences or infrastructure errors produce a nonzero runner exit status.
