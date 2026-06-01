#!/usr/bin/env python3
"""Run bounded nested-mux smoke checks for NoMux validation.

This helper catches obvious regressions in nested mux diagnostics and basic
workspace lifecycle from inside tmux. It does not replace human-attached
validation of physical function keys, nested copy/scrollback, or real nested
Zellij ergonomics.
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


@dataclass(frozen=True)
class MuxProbe:
    name: str
    executable: str | None
    kind: str


DEFAULT_PROBES = [
    MuxProbe(name="tmux", executable="tmux", kind="real nested tmux session"),
    MuxProbe(name="zellij-env", executable=None, kind="nested Zellij diagnostic env smoke"),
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


def selected_probes(names: list[str]) -> list[MuxProbe]:
    if not names:
        return DEFAULT_PROBES

    by_name = {probe.name: probe for probe in DEFAULT_PROBES}
    probes: list[MuxProbe] = []
    for name in names:
        probes.append(
            by_name.get(
                name,
                MuxProbe(name=name, executable=name, kind="custom mux executable"),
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
        "--timeout",
        type=int,
        default=int(os.environ.get("NOMUX_NESTED_MUX_TIMEOUT", "30")),
        help="subprocess timeout in seconds",
    )
    parser.add_argument(
        "--mux",
        action="append",
        default=[],
        help="mux probe to run; repeat to override defaults",
    )
    parser.add_argument("--dry-run", action="store_true", help="list probes without running NoMux")
    parser.add_argument("--self-test", action="store_true", help="run probe inventory self-test")
    return parser.parse_args()


def run(
    cmd: list[str],
    *,
    env: dict[str, str],
    cwd: Path,
    timeout: int,
    check: bool = True,
) -> str:
    completed = subprocess.run(
        cmd,
        cwd=cwd,
        env=env,
        timeout=timeout,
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


def available_probe(probe: MuxProbe) -> bool:
    return probe.executable is None or shutil.which(probe.executable) is not None


def print_probe_inventory(probes: list[MuxProbe]) -> None:
    for probe in probes:
        if available_probe(probe):
            print(f"run {probe.name}: {probe.kind}")
        else:
            print(f"skip {probe.name}: not found")


def shell_quote(value: str) -> str:
    return "'" + value.replace("'", "'\\''") + "'"


def require_contains(output: str, expected: str, label: str) -> None:
    if expected not in output:
        raise RuntimeError(f"{label} did not contain {expected!r}\n{output}")


def run_tmux_probe(
    *,
    nomux_bin: str,
    repo_root: Path,
    timeout: int,
    tmp_root: Path,
) -> None:
    tmux_bin = shutil.which("tmux")
    if tmux_bin is None:
        print("skip tmux: not found")
        return

    session_name = f"nomux-nested-smoke-{os.getpid()}"
    home = tmp_root / "tmux-home"
    output = tmp_root / "tmux-output.txt"
    home.mkdir()

    script = tmp_root / "tmux-script.sh"
    script.write_text(
        "\n".join(
            [
                "set -eu",
                f"export NOMUX_HOME={shell_quote(str(home))}",
                f"{shell_quote(nomux_bin)} doctor > {shell_quote(str(output))} 2>&1",
                f"{shell_quote(nomux_bin)} new --layout simple --detach nested-tmux >> {shell_quote(str(output))} 2>&1",
                f"{shell_quote(nomux_bin)} sessions >> {shell_quote(str(output))} 2>&1",
                "for attempt in 1 2 3 4 5; do",
                f"  if {shell_quote(nomux_bin)} kill nested-tmux --yes >> {shell_quote(str(output))} 2>&1; then",
                "    break",
                "  fi",
                "  if [ \"$attempt\" = 5 ]; then",
                "    exit 1",
                "  fi",
                "  sleep 1",
                "done",
                f"{tmux_bin} wait-for -S {session_name}-done",
            ]
        )
        + "\n",
        encoding="utf-8",
    )

    print("probe tmux: real nested tmux session")
    try:
        run(
            [tmux_bin, "new-session", "-d", "-s", session_name, "sh", str(script)],
            env=os.environ.copy(),
            cwd=repo_root,
            timeout=timeout,
        )
        run(
            [tmux_bin, "wait-for", session_name + "-done"],
            env=os.environ.copy(),
            cwd=repo_root,
            timeout=timeout,
        )
    finally:
        run(
            [tmux_bin, "kill-session", "-t", session_name],
            env=os.environ.copy(),
            cwd=repo_root,
            timeout=timeout,
            check=False,
        )

    text = output.read_text(encoding="utf-8")
    require_contains(text, "tmux=true", "tmux doctor output")
    require_contains(text, "nested-mux", "tmux doctor warnings")
    require_contains(text, "nested-tmux\trunning", "tmux sessions output")
    require_contains(text, "Killed workspace nested-tmux", "tmux cleanup output")
    print("tmux nested smoke passed.")


def run_zellij_env_probe(
    *,
    nomux_bin: str,
    repo_root: Path,
    timeout: int,
    tmp_root: Path,
) -> None:
    home = tmp_root / "zellij-env-home"
    home.mkdir()
    env = os.environ.copy()
    env["NOMUX_HOME"] = str(home)
    env["ZELLIJ"] = "0"

    print("probe zellij-env: nested Zellij diagnostic env smoke")
    output = run([nomux_bin, "doctor"], env=env, cwd=repo_root, timeout=timeout)
    require_contains(output, "zellij=true", "zellij-env doctor output")
    require_contains(output, "nested-mux", "zellij-env doctor warnings")
    print("zellij-env nested diagnostic smoke passed.")


def main() -> int:
    args = parse_args()
    probes = selected_probes(args.mux)

    if args.self_test:
        names = {probe.name for probe in DEFAULT_PROBES}
        assert "tmux" in names
        assert "zellij-env" in names
        print_probe_inventory(DEFAULT_PROBES)
        print("nested_mux_smoke self-test ok")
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

    lock_dir = acquire_validation_lock()
    tmp_root = Path(tempfile.mkdtemp(prefix="nomux-nested-mux-smoke."))
    try:
        print(f"NoMux binary={nomux_bin}")
        print(f"Validation lock={lock_dir}")
        for probe in probes:
            if not available_probe(probe):
                print(f"skip {probe.name}: not found")
                continue
            if probe.name == "tmux":
                run_tmux_probe(
                    nomux_bin=nomux_bin,
                    repo_root=repo_root,
                    timeout=args.timeout,
                    tmp_root=tmp_root,
                )
            elif probe.name == "zellij-env":
                run_zellij_env_probe(
                    nomux_bin=nomux_bin,
                    repo_root=repo_root,
                    timeout=args.timeout,
                    tmp_root=tmp_root,
                )
            else:
                print(f"skip {probe.name}: no built-in smoke for custom mux")
        print("Nested mux smoke passed.")
        return 0
    finally:
        shutil.rmtree(tmp_root, ignore_errors=True)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except RuntimeError as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        raise SystemExit(1) from exc
