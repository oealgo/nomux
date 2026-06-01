#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

matrix="${1:-docs/dogfood-matrix.md}"
validation_log="${NOMUX_VALIDATION_LOG:-docs/validation-log.md}"

if [[ "$matrix" != "--self-test" && ! -f "$matrix" ]]; then
  echo "ERROR: dogfood matrix not found: $matrix" >&2
  exit 2
fi

if [[ "$matrix" != "--self-test" && ! -f "$validation_log" ]]; then
  echo "ERROR: validation log not found: $validation_log" >&2
  exit 2
fi

python3 - "$matrix" "$validation_log" <<'PY'
import re
import sys
from pathlib import Path

matrix_arg = sys.argv[1]
validation_log_arg = sys.argv[2]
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
    "macOS Terminal.app",
    "iTerm2",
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


def validation_log_text(headings: dict[str, str]) -> str:
    parts: list[str] = ["# Validation Log", ""]
    for heading, body in headings.items():
        parts.extend([f"## {heading}", "", body.strip(), ""])
    return "\n".join(parts)


def cells(line: str) -> list[str]:
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def slugify(value: str) -> str:
    lowered = value.lower()
    slug = re.sub(r"[^a-z0-9]+", "-", lowered)
    return slug.strip("-")


def validation_sections(text: str) -> dict[str, str]:
    sections: dict[str, str] = {}
    current_anchor: str | None = None
    current_lines: list[str] = []

    def flush() -> None:
        if current_anchor is not None:
            sections[current_anchor] = "\n".join(current_lines).strip()

    for line in text.splitlines():
        if line.startswith("## "):
            flush()
            current_anchor = slugify(line[3:].strip())
            current_lines = []
        elif current_anchor is not None:
            current_lines.append(line)
    flush()
    return sections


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


def evidence_anchor(value: str) -> str | None:
    match = re.search(r"\]\(validation-log\.md#([^)]+)\)", value)
    if match:
        return match.group(1)
    return None


def section_has_overall_pass(section: str) -> bool:
    return re.search(r"(?im)^-\s*Overall:\s*Pass\b", section) is not None


def section_has_scope_decision(section: str) -> bool:
    return "Scoped:" in section


def validate_matrix_text(text: str, validation_text: str) -> list[str]:
    evidence_sections = validation_sections(validation_text)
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
        has_scoped_cell = False
        for column, value in zip(expected_columns[1:-1], row[1:-1]):
            if not is_releasable_cell(value):
                blocked.append(f"{env} / {column}: {value}")
            if value.startswith("Scoped:"):
                has_scoped_cell = True
        evidence = row[-1]
        anchor = evidence_anchor(evidence)
        if "TODO" in evidence or anchor is None:
            blocked.append(f"{env} / Evidence link: {evidence}")
        elif anchor not in evidence_sections:
            blocked.append(f"{env} / Evidence link target missing: {anchor}")
        else:
            section = evidence_sections[anchor]
            if "TODO" in section:
                blocked.append(f"{env} / Evidence section still contains TODO: {anchor}")
            if has_scoped_cell and not section_has_scope_decision(section):
                blocked.append(f"{env} / Scoped cell lacks validation-log Scoped: decision: {anchor}")
            if not has_scoped_cell and not section_has_overall_pass(section):
                blocked.append(f"{env} / Evidence section does not record Overall: Pass: {anchor}")

    if blocked:
        return [
            "Release gate: blocked by incomplete dogfood matrix cells.",
            "Required cells must be Pass, N/A, or Scoped: <decision>; evidence must link to docs/validation-log.md and record Overall: Pass or a matching Scoped: decision.",
            *[f"- {item}" for item in blocked],
        ]

    return []


def valid_required_row(env: str) -> str:
    return f"| {env} | Pass | Pass | N/A | Pass | Pass | Pass | [evidence](validation-log.md#{slugify(env)}) |"


def run_self_test() -> None:
    valid_log = validation_log_text(
        {
            env: "Result:\n\n- Overall: Pass\n- Release impact: none\n\nDecision:\n\n- pass validation"
            for env in required_environments
        }
    )
    valid_text = matrix_text([valid_required_row(env) for env in required_environments])
    assert validate_matrix_text(valid_text, valid_log) == []

    partial_rows = [valid_required_row(env) for env in required_environments]
    partial_rows[0] = "| Linux local terminal | Partial pass: create only | Pass | N/A | Pass | Pass | Pass | [evidence](validation-log.md#linux) |"
    partial_rows[-1] = "| Existing Zellij session | Pass | Evidence only: bytes captured | Pass | Pass | Pass | Pass | [evidence](validation-log.md#zellij) |"
    partial_errors = "\n".join(validate_matrix_text(matrix_text(partial_rows), valid_log))
    assert "Partial pass: create only" in partial_errors
    assert "Evidence only: bytes captured" in partial_errors

    missing_errors = "\n".join(validate_matrix_text(matrix_text([valid_required_row(required_environments[0])]), valid_log))
    assert "required dogfood matrix rows are missing" in missing_errors

    todo_rows = [valid_required_row(env) for env in required_environments]
    todo_rows[0] = "| Linux local terminal | Pass | Pass | N/A | Pass | Pass | Pass | TODO |"
    todo_errors = "\n".join(validate_matrix_text(matrix_text(todo_rows), valid_log))
    assert "Evidence link: TODO" in todo_errors

    missing_link_rows = [valid_required_row(env) for env in required_environments]
    missing_link_rows[0] = "| Linux local terminal | Pass | Pass | N/A | Pass | Pass | Pass | [evidence](validation-log.md#missing-target) |"
    missing_link_errors = "\n".join(validate_matrix_text(matrix_text(missing_link_rows), valid_log))
    assert "Evidence link target missing: missing-target" in missing_link_errors

    todo_log = validation_log_text(
        {
            env: (
                "Result:\n\n- Overall: TODO pass/fail/blocked"
                if env == "Linux local terminal"
                else "Result:\n\n- Overall: Pass\n- Release impact: none\n\nDecision:\n\n- pass validation"
            )
            for env in required_environments
        }
    )
    todo_log_errors = "\n".join(validate_matrix_text(valid_text, todo_log))
    assert "Evidence section still contains TODO: linux-local-terminal" in todo_log_errors

    no_pass_log = validation_log_text(
        {
            env: (
                "Result:\n\n- Overall: Blocked\n- Release impact: blocks MVP"
                if env == "Linux local terminal"
                else "Result:\n\n- Overall: Pass\n- Release impact: none\n\nDecision:\n\n- pass validation"
            )
            for env in required_environments
        }
    )
    no_pass_errors = "\n".join(validate_matrix_text(valid_text, no_pass_log))
    assert "Evidence section does not record Overall: Pass: linux-local-terminal" in no_pass_errors

    scoped_rows = [valid_required_row(env) for env in required_environments]
    scoped_rows[0] = "| Linux local terminal | Pass | Scoped: F5 unsupported in this terminal | N/A | Pass | Pass | Pass | [evidence](validation-log.md#linux-local-terminal) |"
    scoped_missing_errors = "\n".join(validate_matrix_text(matrix_text(scoped_rows), valid_log))
    assert "Scoped cell lacks validation-log Scoped: decision: linux-local-terminal" in scoped_missing_errors

    scoped_log = validation_log_text(
        {
            env: (
                "Result:\n\n- Overall: Blocked\n- Release impact: narrows scope\n\nDecision:\n\n- Scoped: F5 unsupported in this terminal for MVP."
                if env == "Linux local terminal"
                else "Result:\n\n- Overall: Pass\n- Release impact: none\n\nDecision:\n\n- pass validation"
            )
            for env in required_environments
        }
    )
    assert validate_matrix_text(matrix_text(scoped_rows), scoped_log) == []

    print("release_gate self-test ok")


if matrix_arg == "--self-test":
    run_self_test()
    sys.exit(0)


matrix = Path(matrix_arg)
validation_log = Path(validation_log_arg)
errors = validate_matrix_text(
    matrix.read_text(encoding="utf-8"),
    validation_log.read_text(encoding="utf-8"),
)
if errors:
    for error in errors:
        print(error, file=sys.stderr)
    sys.exit(1)

print("Release gate: required dogfood matrix rows are releaseable.")
PY
