#!/usr/bin/env python3
"""Run a bounded SSH environment smoke for NoMux validation.

This helper verifies remote SSH diagnostics and a detached workspace lifecycle
across two SSH invocations. It does not replace human-attached SSH validation:
it cannot prove physical function-key delivery, copy/scrollback ergonomics, or
interactive discoverability over a real terminal transport.
"""

from __future__ import annotations

import argparse
import os
import shlex
import subprocess
import sys
import tempfile
from pathlib import Path


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", help="SSH host to validate, for example user@example.com")
    parser.add_argument(
        "--remote-dir",
        default=".",
        help="remote repository directory containing the NoMux binary",
    )
    parser.add_argument(
        "--nomux-bin",
        default=os.environ.get("NOMUX_BIN", "target/debug/nomux"),
        help="NoMux binary path on the remote host; default: target/debug/nomux",
    )
    parser.add_argument(
        "--workspace",
        default="ssh-smoke",
        help="temporary workspace name to create on the remote host",
    )
    parser.add_argument(
        "--timeout",
        type=int,
        default=int(os.environ.get("NOMUX_SSH_SMOKE_TIMEOUT", "60")),
        help="timeout per SSH command in seconds",
    )
    parser.add_argument(
        "--ssh-option",
        action="append",
        default=[],
        help="extra ssh option, for example '-p 2222'; repeat as needed",
    )
    parser.add_argument("--dry-run", action="store_true", help="print the remote plan")
    parser.add_argument("--self-test", action="store_true", help="run argument/wording self-test")
    return parser.parse_args()


def shell_quote(value: str) -> str:
    return shlex.quote(value)


def ssh_command(args: argparse.Namespace, remote_script: str) -> list[str]:
    if not args.host:
        raise SystemExit("ERROR: --host is required unless --dry-run or --self-test is used")

    command = ["ssh"]
    for option in args.ssh_option:
        command.extend(shlex.split(option))
    command.extend([args.host, remote_script])
    return command


def run_ssh(args: argparse.Namespace, label: str, remote_script: str) -> str:
    command = ssh_command(args, remote_script)
    print(f"ssh {label}: {args.host}")
    completed = subprocess.run(
        command,
        check=False,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=args.timeout,
    )
    print(completed.stdout, end="")
    if completed.returncode != 0:
        raise RuntimeError(
            f"ssh {label} failed with exit {completed.returncode}: {' '.join(command)}"
        )
    return completed.stdout


def require_contains(output: str, expected: str, label: str) -> None:
    if expected not in output:
        raise RuntimeError(f"{label} did not contain {expected!r}\n{output}")


def remote_home(workspace: str) -> str:
    safe_workspace = "".join(ch if ch.isalnum() or ch in "-_" else "-" for ch in workspace)
    return f"{tempfile.gettempdir()}/nomux-ssh-smoke-{os.getpid()}-{safe_workspace}"


def first_connection_script(args: argparse.Namespace, home: str) -> str:
    return "\n".join(
        [
            "set -eu",
            f"cd {shell_quote(args.remote_dir)}",
            f"export NOMUX_HOME={shell_quote(home)}",
            'printf "NOMUX_HOME=%s\\n" "$NOMUX_HOME"',
            'rm -rf "$NOMUX_HOME"',
            'mkdir -p "$NOMUX_HOME"',
            f"{shell_quote(args.nomux_bin)} doctor",
            f"{shell_quote(args.nomux_bin)} new --layout simple --detach {shell_quote(args.workspace)}",
            f"{shell_quote(args.nomux_bin)} sessions",
        ]
    )


def second_connection_script(args: argparse.Namespace, home: str) -> str:
    return "\n".join(
        [
            "set -eu",
            f"cd {shell_quote(args.remote_dir)}",
            f"export NOMUX_HOME={shell_quote(home)}",
            f"{shell_quote(args.nomux_bin)} sessions",
            f"{shell_quote(args.nomux_bin)} kill {shell_quote(args.workspace)} --yes",
            'rm -rf "$NOMUX_HOME"',
        ]
    )


def cleanup_script(args: argparse.Namespace, home: str) -> str:
    return "\n".join(
        [
            "set +e",
            f"cd {shell_quote(args.remote_dir)}",
            f"export NOMUX_HOME={shell_quote(home)}",
            f"{shell_quote(args.nomux_bin)} kill {shell_quote(args.workspace)} --yes >/dev/null 2>&1",
            'rm -rf "$NOMUX_HOME"',
        ]
    )


def print_plan(args: argparse.Namespace) -> None:
    print("bounded SSH environment smoke")
    print("does not replace human-attached SSH validation")
    print(f"host={args.host or '<required>'}")
    print(f"remote_dir={args.remote_dir}")
    print(f"nomux_bin={args.nomux_bin}")
    print(f"workspace={args.workspace}")
    print("checks: doctor ssh warning, detached create, second-connection sessions, cleanup")


def main() -> int:
    args = parse_args()

    if args.self_test:
        print_plan(args)
        print("ssh_smoke self-test ok")
        return 0

    if args.dry_run:
        print_plan(args)
        return 0

    if not args.host:
        raise SystemExit("ERROR: --host is required")

    home = remote_home(args.workspace)
    try:
        first = run_ssh(args, "first connection", first_connection_script(args, home))
        require_contains(first, "ssh=true", "remote doctor output")
        require_contains(first, "warnings=", "remote doctor output")
        require_contains(first, "ssh", "remote doctor warnings")
        require_contains(first, f"{args.workspace}\trunning", "remote sessions output")

        second = run_ssh(args, "second connection", second_connection_script(args, home))
        require_contains(second, f"{args.workspace}\trunning", "second remote sessions output")
        require_contains(second, f"Killed workspace {args.workspace}", "remote cleanup output")

        print("SSH smoke passed.")
        return 0
    finally:
        if args.host:
            subprocess.run(
                ssh_command(args, cleanup_script(args, home)),
                check=False,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                timeout=args.timeout,
            )


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except RuntimeError as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        raise SystemExit(1) from exc
