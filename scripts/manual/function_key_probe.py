#!/usr/bin/env python3
"""Capture function-key byte sequences in a real terminal.

This is an evidence helper for manual validation. It does not prove NoMux
actions worked; it records what the terminal actually sends for each key.
"""

from __future__ import annotations

import argparse
import curses
import os
import select
import sys
import termios
import time
import tty


DEFAULT_KEYS = ["F2", "F3", "F4", "F5", "F6", "F7", "F8", "F10"]
TERMINFO_NAMES = {
    "F2": "kf2",
    "F3": "kf3",
    "F4": "kf4",
    "F5": "kf5",
    "F6": "kf6",
    "F7": "kf7",
    "F8": "kf8",
    "F10": "kf10",
}


def byte_hex(data: bytes) -> str:
    return " ".join(f"{byte:02x}" for byte in data)


def byte_escape(data: bytes) -> str:
    parts: list[str] = []
    for byte in data:
        if byte == 0x1B:
            parts.append(r"\x1b")
        elif byte == 0x7F:
            parts.append(r"\x7f")
        elif 32 <= byte <= 126:
            parts.append(chr(byte))
        else:
            parts.append(f"\\x{byte:02x}")
    return "".join(parts)


def terminfo_sequences(keys: list[str]) -> dict[str, bytes | None]:
    try:
        curses.setupterm()
    except curses.error:
        return {key: None for key in keys}

    result: dict[str, bytes | None] = {}
    for key in keys:
        value = curses.tigetstr(TERMINFO_NAMES[key])
        result[key] = value if value else None
    return result


def read_key_sequence(timeout: float, idle_timeout: float) -> bytes:
    deadline = time.monotonic() + timeout
    data = bytearray()

    while time.monotonic() < deadline:
        remaining = max(0.0, deadline - time.monotonic())
        readable, _, _ = select.select([sys.stdin], [], [], remaining)
        if readable:
            data.extend(os.read(sys.stdin.fileno(), 1))
            break

    if not data:
        return b""

    while True:
        readable, _, _ = select.select([sys.stdin], [], [], idle_timeout)
        if not readable:
            return bytes(data)
        data.extend(os.read(sys.stdin.fileno(), 1))


def capture(keys: list[str], timeout: float, idle_timeout: float) -> dict[str, bytes]:
    if not sys.stdin.isatty():
        raise SystemExit("function-key probe requires stdin to be a real terminal")

    stdin_fd = sys.stdin.fileno()
    original_attrs = termios.tcgetattr(stdin_fd)
    try:
        tty.setraw(stdin_fd)
        captured: dict[str, bytes] = {}
        for key in keys:
            print(f"Press {key} now...", file=sys.stderr, flush=True)
            captured[key] = read_key_sequence(timeout, idle_timeout)
            print(file=sys.stderr, flush=True)
        return captured
    finally:
        termios.tcsetattr(stdin_fd, termios.TCSADRAIN, original_attrs)


def render_markdown(keys: list[str], captured: dict[str, bytes]) -> str:
    terminfo = terminfo_sequences(keys)
    lines = [
        "## Function Key Probe",
        "",
        f"- TERM: `{os.environ.get('TERM', '')}`",
        f"- COLORTERM: `{os.environ.get('COLORTERM', '')}`",
        f"- SSH_TTY: `{os.environ.get('SSH_TTY', '')}`",
        f"- TMUX: `{os.environ.get('TMUX', '')}`",
        f"- ZELLIJ: `{os.environ.get('ZELLIJ', '')}`",
        "",
        "| Key | Captured escaped | Captured hex | Terminfo escaped | Terminfo hex |",
        "| --- | --- | --- | --- | --- |",
    ]
    for key in keys:
        captured_bytes = captured.get(key, b"")
        terminfo_bytes = terminfo.get(key) or b""
        lines.append(
            "| {key} | `{captured_escaped}` | `{captured_hex}` | `{terminfo_escaped}` | `{terminfo_hex}` |".format(
                key=key,
                captured_escaped=byte_escape(captured_bytes) if captured_bytes else "TIMEOUT",
                captured_hex=byte_hex(captured_bytes) if captured_bytes else "TIMEOUT",
                terminfo_escaped=byte_escape(terminfo_bytes) if terminfo_bytes else "unknown",
                terminfo_hex=byte_hex(terminfo_bytes) if terminfo_bytes else "unknown",
            )
        )
    lines.extend(
        [
            "",
            "Record this table with the matching NoMux action result. A key sequence mismatch is terminal evidence, not by itself a NoMux pass/fail result.",
        ]
    )
    return "\n".join(lines)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--keys",
        default=",".join(DEFAULT_KEYS),
        help="comma-separated keys to capture; default: F2,F3,F4,F5,F6,F7,F8,F10",
    )
    parser.add_argument("--timeout", type=float, default=10.0, help="seconds to wait for each key")
    parser.add_argument(
        "--idle-timeout",
        type=float,
        default=0.08,
        help="seconds of no input that ends a captured key sequence",
    )
    parser.add_argument("--self-test", action="store_true", help="run formatter self-test")
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    if args.self_test:
        assert byte_hex(b"\x1b[13~") == "1b 5b 31 33 7e"
        assert byte_escape(b"\x1b[13~") == r"\x1b[13~"
        assert byte_escape(b"\x7f") == r"\x7f"
        print("function_key_probe self-test ok")
        return 0

    keys = [key.strip().upper() for key in args.keys.split(",") if key.strip()]
    unknown = [key for key in keys if key not in TERMINFO_NAMES]
    if unknown:
        raise SystemExit(f"unsupported key(s): {', '.join(unknown)}")

    captured = capture(keys, args.timeout, args.idle_timeout)
    print(render_markdown(keys, captured))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
