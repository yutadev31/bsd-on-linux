#!/usr/bin/env python3
"""Download and verify the FreeBSD disk image for differential testing."""

import argparse
import hashlib
import lzma
import shutil
import sys
import tempfile
from pathlib import Path
from urllib.request import urlopen

RELEASE = "15.2-RELEASE"
BASE = f"https://download.freebsd.org/releases/VM-IMAGES/{RELEASE}/amd64/Latest"
IMAGE = Path(f"target/freebsd-cloud-{RELEASE}.img")
ARCHIVE = f"FreeBSD-{RELEASE}-amd64-BASIC-CLOUDINIT-ufs.raw.xz"


def download(output: Path):
    if output.exists():
        raise FileExistsError(output)

    with urlopen(f"{BASE}/CHECKSUM.SHA256", timeout=60) as response:
        checksums = dict(
            line.split(" = ", 1)
            for line in response.read().decode("ascii").splitlines()
            if " = " in line
        )

    expected = checksums.get(f"SHA256 ({ARCHIVE})")
    if not expected:
        raise ValueError(f"Missing SHA256 for {ARCHIVE}")

    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as directory:
        archive = Path(directory) / ARCHIVE
        image = Path(directory) / "freebsd.img"

        print(f"Downloading {ARCHIVE}", flush=True)
        with urlopen(f"{BASE}/{ARCHIVE}", timeout=60) as response, archive.open(
            "wb"
        ) as dest:
            shutil.copyfileobj(response, dest)

        with archive.open("rb") as source:
            if hashlib.file_digest(source, "sha256").hexdigest() != expected:
                raise ValueError(f"SHA256 mismatch for {ARCHIVE}")

        print("SHA256 verified. Extracting image.", flush=True)
        with lzma.open(archive) as source, image.open("wb") as dest:
            shutil.copyfileobj(source, dest)

        # Publish only a complete image, even if another download finished first.
        output.hardlink_to(image)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "output", nargs="?", type=Path, default=IMAGE
    )
    args = parser.parse_args()

    try:
        download(args.output)
    except (OSError, ValueError, EOFError, lzma.LZMAError) as error:
        sys.exit(f"Download failed: {error}")

    print(args.output)
