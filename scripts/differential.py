#!/usr/bin/env python3
"""Compare the test programs against a running FreeBSD QEMU guest."""

import argparse
import difflib
import pty
import subprocess
import sys
import tempfile
import time
from contextlib import contextmanager, nullcontext

from download_freebsd import IMAGE, download
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PROGRAMS = ROOT / "target/test-programs"


TERMINAL_TESTS = {"ioctl_termios", "ioctl_winsize"}

# FreeBSD supports F_OGETLK. Check the emulator's explicit rejection locally.
LOCAL_ONLY = {"fcntl_unsupported_command"}


@contextmanager
def terminal():
    master, slave = pty.openpty()
    with open(master, "rb"), open(slave, "rb") as stdin:
        yield stdin


def reference(ssh, binary, needs_terminal):
    # Keep the program's exit status separate from SSH transport failures.
    command = """
set -eu
test "$(uname -s)" = FreeBSD
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
cat > program
chmod +x program
set +e
if [ "$terminal" = yes ]; then
    script -q /dev/null sh -c './program ./program >out 2>err; echo $? >status' </dev/null >/dev/null
    status=$(cat status)
else
    ./program ./program </dev/null >out 2>err
    status=$?
fi
set -e
printf '%s %s\\n' "$status" "$(wc -c <out)"
cat out err
"""
    command = ("terminal=yes\n" if needs_terminal else "terminal=no\n") + command
    result = subprocess.run(
        [*ssh, command], input=binary, stdout=subprocess.PIPE, check=True, timeout=30
    )
    header, _, output = result.stdout.partition(b"\n")
    status, size = map(int, header.split())
    if not 0 <= status <= 255 or not 0 <= size <= len(output):
        raise ValueError("Invalid guest response")
    return status, output[:size], output[size:]


def compare(name, expected, actual):
    matched = True
    for field, left, right in zip(("exit", "stdout", "stderr"), expected, actual):
        if left == right:
            continue
        matched = False
        print(f"{name} {field}", flush=True)
        if field == "exit":
            print(f"FreeBSD {left}, BSD on Linux {right}")
        else:
            diff = difflib.diff_bytes(
                difflib.unified_diff,
                left.splitlines(keepends=True),
                right.splitlines(keepends=True),
                b"FreeBSD",
                b"BSD on Linux",
            )
            for line in diff:
                print(repr(line))
    print(f"{'PASS' if matched else 'FAIL'} {name}")
    return matched


@contextmanager
def guest(port):
    image = ROOT / IMAGE
    if not image.exists():
        download(image)

    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        key = work / "key"
        subprocess.run(
            ["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", key], check=True
        )
        public = (work / "key.pub").read_text().strip()
        (work / "meta-data").write_text("instance-id: bsdonlinux\n")
        (work / "user-data").write_text(f"""#cloud-config
users:
  - name: tester
    shell: /bin/sh
    ssh_authorized_keys:
      - {public}
ssh_pwauth: false
""")
        subprocess.run(
            [
                "xorriso",
                "-as",
                "mkisofs",
                "-quiet",
                "-volid",
                "cidata",
                "-rock",
                "-output",
                "seed.iso",
                "user-data",
                "meta-data",
            ],
            cwd=work,
            check=True,
        )
        ssh = [
            "ssh",
            "-F",
            "/dev/null",
            "-T",
            "-i",
            key,
            "-p",
            str(port),
            "-o",
            "IdentitiesOnly=yes",
            "-o",
            "BatchMode=yes",
            "-o",
            "ConnectTimeout=4",
            "-o",
            "StrictHostKeyChecking=accept-new",
            "-o",
            f"UserKnownHostsFile={work / 'known_hosts'}",
            "tester@127.0.0.1",
        ]
        command = [
            "qemu-system-x86_64",
            "-m",
            "2G",
            "-display",
            "none",
            "-serial",
            "file:console",
            "-no-reboot",
            "-snapshot",
            "-drive",
            f"file={image},format=raw,if=virtio",
            "-cdrom",
            "seed.iso",
            "-nic",
            f"user,restrict=on,model=virtio-net-pci,hostfwd=tcp:127.0.0.1:{port}-:22",
        ]
        print("Starting QEMU and waiting for SSH", flush=True)
        with subprocess.Popen(command, cwd=work) as vm:
            try:
                deadline = time.monotonic() + 240
                while time.monotonic() < deadline:
                    if vm.poll() is not None:
                        raise RuntimeError(f"QEMU exited with status {vm.returncode}")
                    probe = subprocess.run(
                        [*ssh, "uname -s"], capture_output=True, timeout=10
                    )
                    if probe.returncode == 0 and probe.stdout.strip() == b"FreeBSD":
                        break
                    time.sleep(2)
                else:
                    console = (work / "console").read_bytes()[-1500:]
                    raise RuntimeError(f"SSH timeout: {probe.stderr!r}\n{console!r}")
                yield ssh
            finally:
                vm.kill()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("-p", "--port", type=int, default=2222)
    args = parser.parse_args()
    subprocess.run(["cargo", "build"], cwd=ROOT, check=True)
    subprocess.run(["make", "-C", "tests/programs"], cwd=ROOT, check=True)
    programs = sorted(p for p in PROGRAMS.iterdir() if p.is_file())
    if not programs:
        raise ValueError("No test programs found")

    with guest(args.port) as ssh:
        return run_tests(ssh, programs)


def run_tests(ssh, programs):
    matched = True
    for path in programs:
        binary = path.read_bytes()
        needs_terminal = path.name in TERMINAL_TESTS
        if path.name in LOCAL_ONLY:
            expected = (0, b"", b"")
        else:
            expected = reference(ssh, binary, needs_terminal)
        stdin_context = terminal() if needs_terminal else nullcontext(subprocess.DEVNULL)
        with tempfile.TemporaryDirectory() as directory, stdin_context as stdin:
            (Path(directory) / "sysroot").symlink_to(ROOT / "sysroot")
            program = Path(directory) / "program"
            program.write_bytes(binary)
            program.chmod(0o755)
            result = subprocess.run(
                [ROOT / "target/debug/bsdonlinux", "./program", "./program"],
                cwd=directory,
                stdin=stdin,
                capture_output=True,
                timeout=30,
            )
        status = result.returncode
        actual = (128 - status if status < 0 else status, result.stdout, result.stderr)
        matched &= compare(path.name, expected, actual)
    return int(not matched)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
        sys.exit(f"Test infrastructure error: {error}")
