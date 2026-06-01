#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

matrix="${1:-docs/dogfood-matrix.md}"

if [[ ! -f "$matrix" ]]; then
  echo "ERROR: dogfood matrix not found: $matrix" >&2
  exit 2
fi

python3 - "$matrix" <<'PY'
import re
import sys
from pathlib import Path

matrix = Path(sys.argv[1])
expected_columns = [
    "Environment",
    "Core create/reconnect",
    "F-key actions",
    "SSH/nested reconnect",
    "Full-screen programs",
    "Small terminal",
    "Copy/scrollback",
    "Evidence link",
]
required_environments = [
    "Linux local terminal",
    "macOS Terminal.app or iTerm2",
    "VS Code integrated terminal",
    "Basic xterm-compatible terminal",
    "SSH to Linux host",
    "Existing tmux session",
    "Existing Zellij session",
]


def cells(line: str) -> list[str]:
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def is_separator(line: str) -> bool:
    parts = cells(line)
    return bool(parts) and all(re.fullmatch(r":?-{3,}:?", part) for part in parts)


def is_releasable_cell(value: str) -> bool:
    lowered = value.lower()
    if value == "Pass":
        return True
    if value.startswith("N/A"):
        return True
    if value.startswith("Scoped:"):
        return True
    if any(token in lowered for token in ["todo", "not run", "fail", "blocked", "partial", "evidence only"]):
        return False
    return False


lines = matrix.read_text(encoding="utf-8").splitlines()
header_index = next((i for i, line in enumerate(lines) if cells(line) == expected_columns), None)
if header_index is None:
    print("Release gate: coverage matrix header is missing or changed.", file=sys.stderr)
    print("Expected columns:", " | ".join(expected_columns), file=sys.stderr)
    sys.exit(1)

if header_index + 1 >= len(lines) or not is_separator(lines[header_index + 1]):
    print("Release gate: coverage matrix separator row is missing.", file=sys.stderr)
    sys.exit(1)

rows: dict[str, list[str]] = {}
for line in lines[header_index + 2 :]:
    if not line.startswith("|"):
        break
    row = cells(line)
    if len(row) != len(expected_columns):
        print(f"Release gate: malformed matrix row: {line}", file=sys.stderr)
        sys.exit(1)
    rows[row[0]] = row

missing = [env for env in required_environments if env not in rows]
if missing:
    print("Release gate: required dogfood matrix rows are missing.", file=sys.stderr)
    for env in missing:
        print(f"- {env}", file=sys.stderr)
    sys.exit(1)

blocked: list[str] = []
for env in required_environments:
    row = rows[env]
    for column, value in zip(expected_columns[1:-1], row[1:-1]):
        if not is_releasable_cell(value):
            blocked.append(f"{env} / {column}: {value}")
    evidence = row[-1]
    if "TODO" in evidence or "validation-log.md#" not in evidence:
        blocked.append(f"{env} / Evidence link: {evidence}")

if blocked:
    print("Release gate: blocked by incomplete dogfood matrix cells.", file=sys.stderr)
    print("Required cells must be Pass, N/A, or Scoped: <decision>; evidence must link to docs/validation-log.md.", file=sys.stderr)
    for item in blocked:
        print(f"- {item}", file=sys.stderr)
    sys.exit(1)

print("Release gate: required dogfood matrix rows are releaseable.")
PY
