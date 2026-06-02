#!/usr/bin/env python3
"""Run a bounded attached PTY smoke test for generated NoMux F-key bindings."""

from __future__ import annotations

import argparse
import atexit
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

try:
    import pexpect
except ImportError as exc:  # pragma: no cover - depends on local manual env
    raise SystemExit(
        "pexpect is required for this manual PTY smoke; install python3-pexpect"
    ) from exc


ACTION_BAR_PATTERN = r"NoMux(?: [^|\r\n]+)?(?: \||:)"


def acquire_validation_lock() -> Path:
    lock_dir = Path(
        os.environ.get("NOMUX_VALIDATION_LOCK_DIR", "")
        or Path(tempfile.gettempdir()) / "nomux-manual-validation.lock"
    )
    timeout = int(os.environ.get("NOMUX_VALIDATION_LOCK_TIMEOUT", "30"))
    deadline = time.monotonic() + timeout

    while True:
        try:
            lock_dir.mkdir()
        except FileExistsError:
            if time.monotonic() >= deadline:
                print(
                    "ERROR: another NoMux validation appears to be running: "
                    f"{lock_dir}\n"
                    "Wait for it to finish, or remove the lock if no validation "
                    "process is alive.",
                    file=sys.stderr,
                )
                raise SystemExit(2)
            time.sleep(1)
        else:
            atexit.register(lambda: lock_dir.rmdir() if lock_dir.exists() else None)
            return lock_dir


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description=(
            "Open a NoMux workspace in a PTY, send representative function-key "
            "escape sequences, verify visible pane changes, detach, and clean up."
        )
    )
    parser.add_argument(
        "--nomux-bin",
        default=os.environ.get("NOMUX_BIN", "target/debug/nomux"),
        help="NoMux binary to exercise; default: target/debug/nomux or NOMUX_BIN",
    )
    parser.add_argument(
        "--workspace",
        default="pty-fkey-smoke",
        help="temporary workspace name to create",
    )
    parser.add_argument(
        "--timeout",
        type=int,
        default=int(os.environ.get("NOMUX_PTY_TIMEOUT", "15")),
        help="pexpect timeout in seconds",
    )
    return parser.parse_args()


def run(cmd: list[str], *, env: dict[str, str], check: bool = True) -> str:
    completed = subprocess.run(
        cmd,
        env=env,
        check=False,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    if check and completed.returncode != 0:
        raise RuntimeError(
            f"command failed with exit {completed.returncode}: {' '.join(cmd)}\n"
            f"{completed.stdout}"
        )
    return completed.stdout


def expect(child: pexpect.spawn, pattern: str, label: str) -> None:
    try:
        child.expect(pattern)
    except pexpect.TIMEOUT as exc:
        raise RuntimeError(f"timed out waiting for {label}: {pattern}") from exc


def main() -> int:
    args = parse_args()
    repo_root = Path(__file__).resolve().parents[2]
    if "/" in args.nomux_bin:
        nomux_bin = str((repo_root / args.nomux_bin).resolve())
    else:
        nomux_bin = shutil.which(args.nomux_bin) or args.nomux_bin
    if not Path(nomux_bin).exists():
        raise SystemExit(f"NoMux binary not found: {nomux_bin}; run cargo build first")

    lock_dir = acquire_validation_lock()
    tmp_home = tempfile.mkdtemp(prefix="nomux-pty-smoke.")
    env = os.environ.copy()
    env["NOMUX_HOME"] = tmp_home
    env.setdefault("TERM", "xterm-256color")

    child: pexpect.spawn | None = None
    try:
        print(f"NOMUX_HOME={tmp_home}")
        print(f"NoMux binary={nomux_bin}")
        print(f"Validation lock={lock_dir}")
        child = pexpect.spawn(
            nomux_bin,
            ["new", "--layout", "simple", args.workspace],
            cwd=str(repo_root),
            env=env,
            dimensions=(24, 80),
            encoding="utf-8",
            timeout=args.timeout,
        )

        index = child.expect([ACTION_BAR_PATTERN, r"About Zellij", r"Loading Zellij"])
        if index in (1, 2):
            child.send("\x1b")
            expect(child, ACTION_BAR_PATTERN, "NoMux action bar after dismissing overlay")

        steps = [
            ("F2 SS3", "\x1bOQ", r"Pane #\d+"),
            ("F3 CSI", "\x1b[13~", r"Pane #\d+"),
            ("F4 CSI", "\x1b[14~", r"Pane #\d+"),
        ]
        for label, sequence, visible_pattern in steps:
            print(f"send {label}")
            child.send(sequence)
            expect(child, visible_pattern, f"visible pane change after {label}")

        print("send F7 CSI")
        child.send("\x1b[18~")
        expect(child, r"NoMux|Pane #|os@", "screen repaint after F7")

        print("send F8 CSI")
        child.send("\x1b[19~")
        expect(child, ACTION_BAR_PATTERN, "zoomed action/help pane after F8")

        print("send F8 CSI restore")
        child.send("\x1b[19~")
        expect(child, r"Pane #|os@", "restored pane layout after second F8")

        print("send F6 CSI")
        child.send("\x1b[17~")
        expect(child, r"NoMux|Pane #|os@", "screen repaint after F6 close")

        print("send F10 CSI")
        child.send("\x1b[21~")
        expect(child, r"Bye from Zellij!", "clean detach message")
        child.expect(pexpect.EOF)
        child = None

        sessions = run([nomux_bin, "sessions"], env=env)
        print(sessions, end="")
        if f"{args.workspace}\trunning\t" not in sessions:
            raise RuntimeError("workspace was not listed as running after detach")

        run([nomux_bin, "kill", args.workspace, "--yes"], env=env)
        print("PTY F-key smoke passed.")
        return 0
    finally:
        if child is not None and child.isalive():
            child.close(force=True)
        try:
            run([nomux_bin, "kill", args.workspace, "--yes"], env=env, check=False)
        finally:
            shutil.rmtree(tmp_home, ignore_errors=True)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except RuntimeError as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        raise SystemExit(1) from exc
