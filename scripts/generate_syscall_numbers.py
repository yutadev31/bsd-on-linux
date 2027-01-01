#!/usr/bin/env python3

import argparse
import re
from pathlib import Path

PATTERN = re.compile(
    r"^\s*#define\s+(SYS_\w+)\s+(\d+|SYS_\w+)\b",
    re.MULTILINE,
)


def parse_syscalls(source: str) -> dict[str, int]:
    definitions = dict(PATTERN.findall(source))

    def resolve(name: str) -> int:
        value = definitions[name]

        if value.isdecimal():
            return int(value)

        return resolve(value)

    return {name: resolve(name) for name in definitions}


def generate_rust(syscalls: dict[str, int]) -> str:
    lines = [
        "// Automatically generated. Do not edit.",
        "",
        "#![allow(dead_code)]",
        "",
    ]

    for name, number in sorted(syscalls.items(), key=lambda item: item[1]):
        lines.append(f"pub const {name.upper()}: u64 = {number};")

    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("input", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()

    syscalls = parse_syscalls(args.input.read_text())
    args.output.write_text(generate_rust(syscalls))


if __name__ == "__main__":
    main()
