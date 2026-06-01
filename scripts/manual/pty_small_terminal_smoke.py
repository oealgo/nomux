#!/usr/bin/env python3
"""Run a bounded PTY smoke for NoMux in a small terminal.

This helper catches obvious regressions in narrow terminal rendering and detach
survivability. It does not replace human-attached terminal validation because
it cannot prove physical function-key delivery, copy/scrollback ergonomics, or
real terminal emulator wrapping.
"""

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


ACTION_BAR_PATTERN = r"NoMux.*F10|F10.*Help"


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
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--nomux-bin",
        default=os.environ.get("NOMUX_BIN", "target/debug/nomux"),
        help="NoMux binary to exercise; default: target/debug/nomux or NOMUX_BIN",
    )
    parser.add_argument(
        "--workspace",
        default="pty-small-terminal-smoke",
        help="temporary workspace name to create",
    )
    parser.add_argument(
        "--cols",
        type=int,
        default=int(os.environ.get("NOMUX_SMALL_TERM_COLS", "40")),
        help="PTY width in columns",
    )
    parser.add_argument(
        "--rows",
        type=int,
        default=int(os.environ.get("NOMUX_SMALL_TERM_ROWS", "12")),
        help="PTY height in rows",
    )
    parser.add_argument(
        "--timeout",
        type=int,
        default=int(os.environ.get("NOMUX_PTY_TIMEOUT", "20")),
        help="pexpect timeout in seconds",
    )
    parser.add_argument("--dry-run", action="store_true", help="print dimensions without running NoMux")
    parser.add_argument("--self-test", action="store_true", help="run argument/default self-test")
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


def resolve_nomux_bin(repo_root: Path, requested: str) -> str:
    if "/" in requested:
        resolved = str((repo_root / requested).resolve())
    else:
        resolved = shutil.which(requested) or requested
    if not Path(resolved).exists():
        raise SystemExit(f"NoMux binary not found: {resolved}; run cargo build first")
    return resolved


def main() -> int:
    args = parse_args()

    if args.self_test:
        assert args.cols > 0
        assert args.rows > 0
        print("small terminal dimensions=40x12")
        print("pty_small_terminal_smoke self-test ok")
        return 0

    if args.dry_run:
        print(f"small terminal dimensions={args.cols}x{args.rows}")
        return 0

    repo_root = Path(__file__).resolve().parents[2]
    nomux_bin = resolve_nomux_bin(repo_root, args.nomux_bin)
    lock_dir = acquire_validation_lock()
    tmp_home = tempfile.mkdtemp(prefix="nomux-pty-small-terminal-smoke.")
    env = os.environ.copy()
    env["NOMUX_HOME"] = tmp_home
    env.setdefault("TERM", "xterm-256color")
    env["PS1"] = "$ "

    child: pexpect.spawn | None = None
    try:
        print(f"NOMUX_HOME={tmp_home}")
        print(f"NoMux binary={nomux_bin}")
        print(f"Validation lock={lock_dir}")
        print(f"small terminal dimensions={args.cols}x{args.rows}")

        bar = run(
            [nomux_bin, "action", "bar", "--width", str(args.cols), "--ascii"],
            env=env,
        )
        print("action bar preview:")
        print(bar, end="")
        if "F10" not in bar or "Help" not in bar:
            raise RuntimeError("small-width action bar did not preserve F10 and Help")

        child = pexpect.spawn(
            nomux_bin,
            ["new", "--layout", "simple", args.workspace],
            cwd=str(repo_root),
            env=env,
            dimensions=(args.rows, args.cols),
            encoding="utf-8",
            timeout=args.timeout,
        )

        index = child.expect([ACTION_BAR_PATTERN, r"About Zellij", r"Loading Zellij"])
        if index in (1, 2):
            child.send("\x1b")
            expect(child, ACTION_BAR_PATTERN, "small terminal NoMux action bar after overlay")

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
        print("PTY small-terminal smoke passed.")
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
