#!/usr/bin/env python3
"""Run a bounded PTY smoke for common pane programs inside a NoMux workspace.

This is automated evidence for obvious full-screen/program regressions. It does
not replace the human-attached terminal matrix because it cannot prove physical
function-key behavior, copy/scrollback ergonomics, or human discoverability.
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
from dataclasses import dataclass
from pathlib import Path

try:
    import pexpect
except ImportError as exc:  # pragma: no cover - depends on local manual env
    raise SystemExit(
        "pexpect is required for this manual PTY smoke; install python3-pexpect"
    ) from exc


ACTION_BAR_PATTERN = r"NoMux(?: [^|\r\n]+)?(?: \||:)"


@dataclass(frozen=True)
class ProgramProbe:
    name: str
    command: str
    ready_pattern: str
    keys: tuple[str, ...]
    done_pattern: str
    kind: str


DEFAULT_PROBES = [
    ProgramProbe(
        name="vim",
        command="vim -Nu NONE -n /tmp/nomux-pty-vim.txt",
        ready_pattern=r"nomux-pty-vim|\/tmp\/nomux-pty-vim.txt",
        keys=("i", "nomux vim ok", "\x1b", ":q!\r"),
        done_pattern=r"[$#] ",
        kind="full-screen editor",
    ),
    ProgramProbe(
        name="less",
        command="printf 'nomux less ok\\nsecond line\\n' >/tmp/nomux-pty-less.txt; less /tmp/nomux-pty-less.txt",
        ready_pattern=r"nomux less ok",
        keys=("j", "k", "q"),
        done_pattern=r"[$#] ",
        kind="full-screen pager",
    ),
    ProgramProbe(
        name="htop",
        command="htop",
        ready_pattern=r"htop|CPU|Mem|Load average",
        keys=("q",),
        done_pattern=r"[$#] ",
        kind="full-screen monitor",
    ),
    ProgramProbe(
        name="python3",
        command="python3 -q",
        ready_pattern=r">>> ",
        keys=('print("nomux repl ok")\r', "\x04"),
        done_pattern=r"nomux repl ok",
        kind="REPL",
    ),
    ProgramProbe(
        name="node",
        command="node",
        ready_pattern=r"> ",
        keys=('console.log("nomux node repl ok")\r', ".exit\r"),
        done_pattern=r"nomux node repl ok",
        kind="REPL",
    ),
]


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


def selected_probes(names: list[str]) -> list[ProgramProbe]:
    if not names:
        return DEFAULT_PROBES

    by_name = {probe.name: probe for probe in DEFAULT_PROBES}
    probes: list[ProgramProbe] = []
    for name in names:
        probes.append(
            by_name.get(
                name,
                ProgramProbe(
                    name=name,
                    command=name,
                    ready_pattern=r".+",
                    keys=("\x03",),
                    done_pattern=r"[$#] ",
                    kind="custom",
                ),
            )
        )
    return probes


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--nomux-bin",
        default=os.environ.get("NOMUX_BIN", "target/debug/nomux"),
        help="NoMux binary to exercise; default: target/debug/nomux or NOMUX_BIN",
    )
    parser.add_argument(
        "--workspace",
        default="pty-program-smoke",
        help="temporary workspace name to create",
    )
    parser.add_argument(
        "--timeout",
        type=int,
        default=int(os.environ.get("NOMUX_PTY_TIMEOUT", "20")),
        help="pexpect timeout in seconds",
    )
    parser.add_argument(
        "--program",
        action="append",
        default=[],
        help="program probe to run; repeat to override defaults",
    )
    parser.add_argument("--dry-run", action="store_true", help="list probes without running NoMux")
    parser.add_argument("--self-test", action="store_true", help="run probe inventory self-test")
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


def available_probe(probe: ProgramProbe) -> bool:
    return shutil.which(probe.name) is not None


def print_probe_inventory(probes: list[ProgramProbe]) -> None:
    for probe in probes:
        if available_probe(probe):
            print(f"run {probe.name}: {probe.kind}")
        else:
            print(f"skip {probe.name}: not found")


def shell_quote(command: str) -> str:
    return "'" + command.replace("'", "'\\''") + "'"


def exercise_probe(child: pexpect.spawn, probe: ProgramProbe) -> None:
    print(f"probe {probe.name}: {probe.kind}")
    child.sendline(probe.command)
    expect(child, probe.ready_pattern, f"{probe.name} ready")
    for key in probe.keys:
        child.send(key)
        time.sleep(0.1)
    expect(child, probe.done_pattern, f"{probe.name} returned expected output/prompt")


def main() -> int:
    args = parse_args()
    probes = selected_probes(args.program)

    if args.self_test:
        names = {probe.name for probe in DEFAULT_PROBES}
        kinds = {probe.kind for probe in DEFAULT_PROBES}
        assert "less" in names
        assert "htop" in names
        assert "REPL" in kinds
        print_probe_inventory(DEFAULT_PROBES)
        print("pty_program_smoke self-test ok")
        return 0

    if args.dry_run:
        print_probe_inventory(probes)
        return 0

    repo_root = Path(__file__).resolve().parents[2]
    if "/" in args.nomux_bin:
        nomux_bin = str((repo_root / args.nomux_bin).resolve())
    else:
        nomux_bin = shutil.which(args.nomux_bin) or args.nomux_bin
    if not Path(nomux_bin).exists():
        raise SystemExit(f"NoMux binary not found: {nomux_bin}; run cargo build first")

    runnable = [probe for probe in probes if available_probe(probe)]
    skipped = [probe for probe in probes if not available_probe(probe)]
    if not runnable:
        raise SystemExit("No requested pane-program probes are available on PATH")

    lock_dir = acquire_validation_lock()
    tmp_home = tempfile.mkdtemp(prefix="nomux-pty-program-smoke.")
    env = os.environ.copy()
    env["NOMUX_HOME"] = tmp_home
    env.setdefault("TERM", "xterm-256color")
    env["PS1"] = "$ "

    child: pexpect.spawn | None = None
    try:
        print(f"NOMUX_HOME={tmp_home}")
        print(f"NoMux binary={nomux_bin}")
        print(f"Validation lock={lock_dir}")
        for probe in skipped:
            print(f"skip {probe.name}: not found")

        child = pexpect.spawn(
            nomux_bin,
            ["new", "--layout", "simple", args.workspace],
            cwd=str(repo_root),
            env=env,
            dimensions=(28, 100),
            encoding="utf-8",
            timeout=args.timeout,
        )

        index = child.expect([ACTION_BAR_PATTERN, r"About Zellij", r"Loading Zellij"])
        if index in (1, 2):
            child.send("\x1b")
            expect(child, ACTION_BAR_PATTERN, "NoMux action bar after dismissing overlay")

        child.sendline(f"export PS1={shell_quote('$ ')}")
        expect(child, r"[$#] ", "shell prompt")

        for probe in runnable:
            exercise_probe(child, probe)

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
        print("PTY pane-program smoke passed.")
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
