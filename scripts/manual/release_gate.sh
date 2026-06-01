#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

matrix="${1:-docs/dogfood-matrix.md}"

if [[ "$matrix" != "--self-test" && ! -f "$matrix" ]]; then
  echo "ERROR: dogfood matrix not found: $matrix" >&2
  exit 2
fi

python3 - "$matrix" <<'PY'
import re
import sys
from pathlib import Path

matrix_arg = sys.argv[1]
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


def matrix_text(rows: list[str]) -> str:
    return "\n".join(
        [
            "# Dogfood Matrix",
            "",
            "| " + " | ".join(expected_columns) + " |",
            "| --- | --- | --- | --- | --- | --- | --- | --- |",
            *rows,
            "",
        ]
    )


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


def validate_matrix_text(text: str) -> list[str]:
    lines = text.splitlines()
    header_index = next((i for i, line in enumerate(lines) if cells(line) == expected_columns), None)
    if header_index is None:
        return [
            "Release gate: coverage matrix header is missing or changed.",
            "Expected columns: " + " | ".join(expected_columns),
        ]

    if header_index + 1 >= len(lines) or not is_separator(lines[header_index + 1]):
        return ["Release gate: coverage matrix separator row is missing."]

    rows: dict[str, list[str]] = {}
    for line in lines[header_index + 2 :]:
        if not line.startswith("|"):
            break
        row = cells(line)
        if len(row) != len(expected_columns):
            return [f"Release gate: malformed matrix row: {line}"]
        rows[row[0]] = row

    missing = [env for env in required_environments if env not in rows]
    if missing:
        return [
            "Release gate: required dogfood matrix rows are missing.",
            *[f"- {env}" for env in missing],
        ]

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
        return [
            "Release gate: blocked by incomplete dogfood matrix cells.",
            "Required cells must be Pass, N/A, or Scoped: <decision>; evidence must link to docs/validation-log.md.",
            *[f"- {item}" for item in blocked],
        ]

    return []


def valid_required_row(env: str) -> str:
    return f"| {env} | Pass | Pass | N/A | Pass | Pass | Pass | [evidence](validation-log.md#{env.lower().replace(' ', '-')}) |"


def run_self_test() -> None:
    valid_text = matrix_text([valid_required_row(env) for env in required_environments])
    assert validate_matrix_text(valid_text) == []

    partial_rows = [valid_required_row(env) for env in required_environments]
    partial_rows[0] = "| Linux local terminal | Partial pass: create only | Pass | N/A | Pass | Pass | Pass | [evidence](validation-log.md#linux) |"
    partial_rows[-1] = "| Existing Zellij session | Pass | Evidence only: bytes captured | Pass | Pass | Pass | Pass | [evidence](validation-log.md#zellij) |"
    partial_errors = "\n".join(validate_matrix_text(matrix_text(partial_rows)))
    assert "Partial pass: create only" in partial_errors
    assert "Evidence only: bytes captured" in partial_errors

    missing_errors = "\n".join(validate_matrix_text(matrix_text([valid_required_row(required_environments[0])])))
    assert "required dogfood matrix rows are missing" in missing_errors

    todo_rows = [valid_required_row(env) for env in required_environments]
    todo_rows[0] = "| Linux local terminal | Pass | Pass | N/A | Pass | Pass | Pass | TODO |"
    todo_errors = "\n".join(validate_matrix_text(matrix_text(todo_rows)))
    assert "Evidence link: TODO" in todo_errors

    print("release_gate self-test ok")


if matrix_arg == "--self-test":
    run_self_test()
    sys.exit(0)


matrix = Path(matrix_arg)
errors = validate_matrix_text(matrix.read_text(encoding="utf-8"))
if errors:
    for error in errors:
        print(error, file=sys.stderr)
    sys.exit(1)

print("Release gate: required dogfood matrix rows are releaseable.")
PY
