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
    "App-shell plugin",
    "Install behavior",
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
supplemental_smoke_environments = {
    "Bounded SSH smoke",
    "Codex Linux PTY smoke",
}


def matrix_text(rows: list[str]) -> str:
    return "\n".join(
        [
            "# Dogfood Matrix",
            "",
            "| " + " | ".join(expected_columns) + " |",
            "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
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
    duplicate_anchors: set[str] = set()
    current_anchor: str | None = None
    current_lines: list[str] = []

    def flush() -> None:
        if current_anchor is not None:
            if current_anchor in sections:
                duplicate_anchors.add(current_anchor)
            sections[current_anchor] = "\n".join(current_lines).strip()

    for line in text.splitlines():
        if line.startswith("## "):
            flush()
            current_anchor = slugify(line[3:].strip())
            current_lines = []
        elif current_anchor is not None:
            current_lines.append(line)
    flush()
    sections["__duplicate_anchors__"] = "\n".join(sorted(duplicate_anchors))
    return sections


def is_separator(line: str) -> bool:
    parts = cells(line)
    return bool(parts) and all(re.fullmatch(r":?-{3,}:?", part) for part in parts)


def n_a_allowed(env: str, column: str) -> bool:
    local_terminal_rows = {
        "Linux local terminal",
        "macOS Terminal.app",
        "iTerm2",
        "VS Code integrated terminal",
        "Basic xterm-compatible terminal",
    }
    return env in local_terminal_rows and column == "SSH/nested reconnect"


def is_releasable_cell(env: str, column: str, value: str) -> bool:
    lowered = value.lower()
    if value == "Pass":
        return True
    if value.startswith("N/A") and n_a_allowed(env, column):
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


def evidence_anchors(value: str) -> list[str]:
    return re.findall(r"\]\(validation-log\.md#([^)]+)\)", value)


def section_has_overall_pass(section: str) -> bool:
    return re.search(r"(?im)^-\s*Overall:\s*Pass\b", section) is not None


def section_has_scope_decisions(section: str, decisions: list[str]) -> bool:
    return all(
        re.search(rf"(?im)^-\s*{re.escape(decision)}\b", section) is not None
        for decision in decisions
    )


def section_has_unchecked_checklist_items(section: str) -> bool:
    return re.search(r"(?m)^-\s*\[\s\]\s+", section) is not None


def is_placeholder_evidence(value: str) -> bool:
    stripped = value.strip()
    lowered = stripped.lower()
    return not stripped or any(
        token in lowered
        for token in [
            "todo",
            "not recorded",
            "not run",
            "n/a",
            "unknown",
            "placeholder",
        ]
    )


def section_has_complete_fkey_evidence(section: str) -> bool:
    required_keys = {"F2", "F3", "F4", "F5", "F6", "F7", "F8", "F10"}
    evidence: dict[str, tuple[str, str]] = {}

    for line in section.splitlines():
        if not line.startswith("|"):
            continue
        row = cells(line)
        if len(row) < 3:
            continue
        if row[0] in {"Key", "---"} or re.fullmatch(r":?-{3,}:?", row[0]):
            continue
        key = row[0].strip("` ")
        if key in required_keys:
            evidence[key] = (row[1], row[2])

    if set(evidence) != required_keys:
        return False

    return all(
        not is_placeholder_evidence(bytes_value)
        and not is_placeholder_evidence(behavior_value)
        for bytes_value, behavior_value in evidence.values()
    )


def matrix_cell_evidence(section: str) -> dict[str, tuple[str, str]]:
    evidence: dict[str, tuple[str, str]] = {}

    for line in section.splitlines():
        if not line.startswith("|"):
            continue
        row = cells(line)
        if len(row) < 3:
            continue
        cell_name = row[0]
        if cell_name in {"Matrix cell", "---"} or re.fullmatch(r":?-{3,}:?", cell_name):
            continue
        if cell_name in expected_columns[1:-1]:
            evidence[cell_name] = (row[1], row[2])

    return evidence


def section_has_matrix_cell_pass_evidence(section: str, column: str) -> bool:
    evidence = matrix_cell_evidence(section)
    if column not in evidence:
        return False

    result, summary = evidence[column]
    return result == "Pass" and not is_placeholder_evidence(summary)


def validate_matrix_text(text: str, validation_text: str) -> list[str]:
    evidence_sections = validation_sections(validation_text)
    duplicate_anchors = evidence_sections.pop("__duplicate_anchors__", "")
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
    duplicate_rows: list[str] = []
    for line in lines[header_index + 2 :]:
        if not line.startswith("|"):
            break
        row = cells(line)
        if len(row) != len(expected_columns):
            return [f"Release gate: malformed matrix row: {line}"]
        if row[0] in rows:
            duplicate_rows.append(row[0])
        rows[row[0]] = row

    if duplicate_rows:
        return [
            "Release gate: duplicate required dogfood matrix rows are not allowed.",
            *[f"- {env}" for env in sorted(set(duplicate_rows))],
        ]

    if duplicate_anchors:
        return [
            "Release gate: duplicate validation-log anchors are not allowed.",
            *[f"- {anchor}" for anchor in duplicate_anchors.splitlines()],
        ]

    missing = [env for env in required_environments if env not in rows]
    if missing:
        return [
            "Release gate: required dogfood matrix rows are missing.",
            *[f"- {env}" for env in missing],
        ]

    blocked: list[str] = []
    for env in sorted(supplemental_smoke_environments & rows.keys()):
        row = rows[env]
        for column, value in zip(expected_columns[1:-1], row[1:-1]):
            if value == "Pass" or value.startswith("Scoped:"):
                blocked.append(
                    f"{env} / supplemental row must remain bounded smoke evidence: {column}: {value}"
                )
            elif not (value.startswith("Partial pass") or value.startswith("N/A: bounded smoke only")):
                blocked.append(f"{env} / supplemental bounded-smoke cell is unclear: {column}: {value}")
        anchors = evidence_anchors(row[-1])
        if not anchors:
            blocked.append(f"{env} / Evidence link: {row[-1]}")
        for anchor in anchors:
            if anchor not in evidence_sections:
                blocked.append(f"{env} / Evidence link target missing: {anchor}")

    for env in required_environments:
        row = rows[env]
        has_scoped_cell = False
        scoped_decisions: list[str] = []
        for column, value in zip(expected_columns[1:-1], row[1:-1]):
            if not is_releasable_cell(env, column, value):
                blocked.append(f"{env} / {column}: {value}")
            if value.startswith("Scoped:"):
                has_scoped_cell = True
                scoped_decisions.append(value)
        evidence = row[-1]
        anchor = evidence_anchor(evidence)
        if "TODO" in evidence or anchor is None:
            blocked.append(f"{env} / Evidence link: {evidence}")
        elif slugify(env) not in anchor:
            blocked.append(f"{env} / Evidence link target does not match row: {anchor}")
        elif anchor not in evidence_sections:
            blocked.append(f"{env} / Evidence link target missing: {anchor}")
        else:
            section = evidence_sections[anchor]
            if "TODO" in section:
                blocked.append(f"{env} / Evidence section still contains TODO: {anchor}")
            if section_has_unchecked_checklist_items(section):
                blocked.append(f"{env} / Evidence section still has unchecked checklist items: {anchor}")
            if has_scoped_cell and not section_has_scope_decisions(section, scoped_decisions):
                blocked.append(f"{env} / Scoped cell lacks matching validation-log decision: {anchor}")
            if not has_scoped_cell and not section_has_overall_pass(section):
                blocked.append(f"{env} / Evidence section does not record Overall: Pass: {anchor}")
            for column, value in zip(expected_columns[1:-1], row[1:-1]):
                if value != "Pass":
                    continue
                if not section_has_matrix_cell_pass_evidence(section, column):
                    blocked.append(
                        f"{env} / {column} Pass lacks matching Matrix Cell Evidence: {anchor}"
                    )
                if column == "F-key actions" and not section_has_complete_fkey_evidence(section):
                    blocked.append(
                        f"{env} / F-key actions Pass lacks complete physical byte and behavior evidence: {anchor}"
                    )

    if blocked:
        return [
            "Release gate: blocked by incomplete dogfood matrix cells.",
            "Required cells must be Pass, N/A, or Scoped: <decision>; evidence must link to docs/validation-log.md and record Overall: Pass or a matching Scoped: decision.",
            *[f"- {item}" for item in blocked],
        ]

    return []


def valid_required_row(env: str) -> str:
    ssh_nested = "N/A" if n_a_allowed(env, "SSH/nested reconnect") else "Pass"
    return f"| {env} | Pass | Pass | {ssh_nested} | Pass | Pass | Pass | Pass | Pass | [evidence](validation-log.md#{slugify(env)}) |"


def valid_supplemental_row() -> str:
    return "| Codex Linux PTY smoke | Partial pass: create, detach, attachability | Partial pass: bounded F-key smoke | Partial pass: bounded nested smoke | Partial pass: bounded pane-program smoke | Partial pass: bounded 40x12 PTY smoke | N/A: bounded smoke only | N/A: bounded smoke only | Partial pass: dry-run/source checks only | [evidence](validation-log.md#linux-pty-f-key-action-smoke), [evidence](validation-log.md#linux-pty-small-terminal-smoke) |"


def valid_ssh_supplemental_row() -> str:
    return "| Bounded SSH smoke | Partial pass: detached create/list/cleanup over SSH | N/A: bounded smoke only | Partial pass: SSH diagnostic and second-command list smoke | N/A: bounded smoke only | N/A: bounded smoke only | N/A: bounded smoke only | N/A: bounded smoke only | N/A: bounded smoke only | [evidence](validation-log.md#bounded-ssh-smoke-helper) |"


def fkey_evidence_table() -> str:
    return """
Physical Key Sequence Evidence:

| Key | Physical bytes | Observed behavior |
| --- | --- | --- |
| F2 | ESC O Q | opened a new shell pane |
| F3 | ESC [13~ | split right |
| F4 | ESC [14~ | split down |
| F5 | ESC [15~ | rename flow appeared and was understandable |
| F6 | ESC [17~ | close behavior was clear |
| F7 | ESC [18~ | focused next pane |
| F8 | ESC [19~ | zoom toggled |
| F10 | ESC [21~ | detached without killing workspace |
"""


def matrix_cell_evidence_table(env: str) -> str:
    ssh_nested_result = "N/A" if n_a_allowed(env, "SSH/nested reconnect") else "Pass"
    ssh_nested_summary = (
        "local terminal row; SSH and nested reconnect are covered by separate rows"
        if ssh_nested_result == "N/A"
        else "SSH or nested reconnect was observed and reconnect remained discoverable"
    )
    return f"""
Matrix Cell Evidence:

| Matrix cell | Result | Evidence summary |
| --- | --- | --- |
| Core create/reconnect | Pass | created, detached, listed, reattached, and cleaned up workspace |
| F-key actions | Pass | physical bytes and matching NoMux/Zellij behavior recorded below |
| SSH/nested reconnect | {ssh_nested_result} | {ssh_nested_summary} |
| Full-screen programs | Pass | pane-program keys were tested without NoMux stealing normal input |
| Small terminal | Pass | narrow terminal display remained legible and detach/reconnect stayed visible |
| Copy/scrollback | Pass | terminal copy and scrollback fallback were usable |
| App-shell plugin | Pass | plugin menu opens with keyboard and mouse or fallback is explicitly validated |
| Install behavior | Pass | one-command install or local source install was verified |
"""


def required_pass_body(env: str = "SSH to Linux host") -> str:
    return (
        "Result:\n\n"
        "- Overall: Pass\n"
        "- Release impact: none\n\n"
        "Decision:\n\n"
        "- pass validation\n\n"
        f"{matrix_cell_evidence_table(env)}\n\n"
        f"{fkey_evidence_table()}"
    )


def run_self_test() -> None:
    def assert_no_errors(errors: list[str]) -> None:
        assert errors == [], repr(errors)

    valid_log = validation_log_text(
        {
            env: required_pass_body(env)
            for env in required_environments
        }
    )
    valid_text = matrix_text([valid_required_row(env) for env in required_environments])
    assert_no_errors(validate_matrix_text(valid_text, valid_log))

    supplemental_valid_log = validation_log_text(
        {
            **{
                env: required_pass_body(env)
                for env in required_environments
            },
            "Linux PTY F-Key Action Smoke": "Result:\n\n- Overall: Partial pass\n- Release impact: bounded smoke evidence",
            "Linux PTY Small Terminal Smoke": "Result:\n\n- Overall: Partial pass\n- Release impact: bounded smoke evidence",
            "Bounded SSH Smoke Helper": "Result:\n\n- Overall: Partial pass\n- Release impact: bounded smoke evidence",
        }
    )
    assert_no_errors(
        validate_matrix_text(
            matrix_text(
                [
                    valid_supplemental_row(),
                    valid_ssh_supplemental_row(),
                    *[valid_required_row(env) for env in required_environments],
                ]
            ),
            supplemental_valid_log,
        )
    )

    supplemental_pass_rows = [
        valid_supplemental_row(),
        valid_ssh_supplemental_row(),
        *[valid_required_row(env) for env in required_environments],
    ]
    supplemental_pass_rows[0] = "| Codex Linux PTY smoke | Pass | Pass | Pass | Pass | Pass | Pass | Pass | Pass | [evidence](validation-log.md#linux-pty-f-key-action-smoke) |"
    supplemental_pass_errors = "\n".join(validate_matrix_text(matrix_text(supplemental_pass_rows), valid_log))
    assert "Codex Linux PTY smoke / supplemental row must remain bounded smoke evidence" in supplemental_pass_errors

    ssh_supplemental_pass_rows = [
        valid_supplemental_row(),
        valid_ssh_supplemental_row(),
        *[valid_required_row(env) for env in required_environments],
    ]
    ssh_supplemental_pass_rows[1] = "| Bounded SSH smoke | Pass | N/A: bounded smoke only | Pass | N/A: bounded smoke only | N/A: bounded smoke only | N/A: bounded smoke only | N/A: bounded smoke only | N/A: bounded smoke only | [evidence](validation-log.md#bounded-ssh-smoke-helper) |"
    ssh_supplemental_pass_errors = "\n".join(
        validate_matrix_text(matrix_text(ssh_supplemental_pass_rows), supplemental_valid_log)
    )
    assert "Bounded SSH smoke / supplemental row must remain bounded smoke evidence" in ssh_supplemental_pass_errors

    partial_rows = [valid_required_row(env) for env in required_environments]
    partial_rows[0] = "| Linux local terminal | Partial pass: create only | Pass | N/A | Pass | Pass | Pass | Pass | Pass | [evidence](validation-log.md#linux) |"
    partial_rows[-1] = "| Existing Zellij session | Pass | Evidence only: bytes captured | Pass | Pass | Pass | Pass | Pass | Pass | [evidence](validation-log.md#zellij) |"
    partial_errors = "\n".join(validate_matrix_text(matrix_text(partial_rows), valid_log))
    assert "Partial pass: create only" in partial_errors
    assert "Evidence only: bytes captured" in partial_errors

    missing_fkey_log = validation_log_text(
        {
            env: (
                "Result:\n\n- Overall: Pass\n- Release impact: none\n\nDecision:\n\n- pass validation"
                if env == "Linux local terminal"
                else required_pass_body(env)
            )
            for env in required_environments
        }
    )
    missing_fkey_errors = "\n".join(validate_matrix_text(valid_text, missing_fkey_log))
    assert "F-key actions Pass lacks complete physical byte and behavior evidence" in missing_fkey_errors

    missing_matrix_cell_log = validation_log_text(
        {
            env: (
                required_pass_body(env).replace(
                    "| Core create/reconnect | Pass | created, detached, listed, reattached, and cleaned up workspace |\n",
                    "",
                )
                if env == "Linux local terminal"
                else required_pass_body(env)
            )
            for env in required_environments
        }
    )
    missing_matrix_cell_errors = "\n".join(validate_matrix_text(valid_text, missing_matrix_cell_log))
    assert "Core create/reconnect Pass lacks matching Matrix Cell Evidence" in missing_matrix_cell_errors

    unchecked_checklist_log = validation_log_text(
        {
            env: (
                required_pass_body(env)
                + "\n\nManual Checklist:\n\n- [ ] Reconnect after detach works.\n"
                if env == "Linux local terminal"
                else required_pass_body(env)
            )
            for env in required_environments
        }
    )
    unchecked_checklist_errors = "\n".join(validate_matrix_text(valid_text, unchecked_checklist_log))
    assert "Evidence section still has unchecked checklist items: linux-local-terminal" in unchecked_checklist_errors

    incomplete_fkey_log = validation_log_text(
        {
            env: (
                required_pass_body(env).replace("| F10 | ESC [21~ | detached without killing workspace |\n", "")
                if env == "Linux local terminal"
                else required_pass_body(env)
            )
            for env in required_environments
        }
    )
    incomplete_fkey_errors = "\n".join(validate_matrix_text(valid_text, incomplete_fkey_log))
    assert "F-key actions Pass lacks complete physical byte and behavior evidence" in incomplete_fkey_errors

    invalid_na_rows = [valid_required_row(env) for env in required_environments]
    invalid_na_rows[-1] = "| Existing Zellij session | Pass | Pass | N/A | Pass | Pass | Pass | Pass | Pass | [evidence](validation-log.md#existing-zellij-session) |"
    invalid_na_errors = "\n".join(validate_matrix_text(matrix_text(invalid_na_rows), valid_log))
    assert "Existing Zellij session / SSH/nested reconnect: N/A" in invalid_na_errors

    missing_errors = "\n".join(validate_matrix_text(matrix_text([valid_required_row(required_environments[0])]), valid_log))
    assert "required dogfood matrix rows are missing" in missing_errors

    duplicate_rows = [valid_required_row(env) for env in required_environments]
    duplicate_rows.append(valid_required_row("Linux local terminal"))
    duplicate_row_errors = "\n".join(validate_matrix_text(matrix_text(duplicate_rows), valid_log))
    assert "duplicate required dogfood matrix rows" in duplicate_row_errors

    todo_rows = [valid_required_row(env) for env in required_environments]
    todo_rows[0] = "| Linux local terminal | Pass | Pass | N/A | Pass | Pass | Pass | Pass | Pass | TODO |"
    todo_errors = "\n".join(validate_matrix_text(matrix_text(todo_rows), valid_log))
    assert "Evidence link: TODO" in todo_errors

    wrong_link_rows = [valid_required_row(env) for env in required_environments]
    wrong_link_rows[0] = "| Linux local terminal | Pass | Pass | N/A | Pass | Pass | Pass | Pass | Pass | [evidence](validation-log.md#default-width-action-bar-discoverability) |"
    wrong_link_errors = "\n".join(validate_matrix_text(matrix_text(wrong_link_rows), valid_log))
    assert "Evidence link target does not match row" in wrong_link_errors

    missing_link_rows = [valid_required_row(env) for env in required_environments]
    missing_link_rows[0] = "| Linux local terminal | Pass | Pass | N/A | Pass | Pass | Pass | Pass | Pass | [evidence](validation-log.md#linux-local-terminal-missing-target) |"
    missing_link_errors = "\n".join(validate_matrix_text(matrix_text(missing_link_rows), valid_log))
    assert "Evidence link target missing: linux-local-terminal-missing-target" in missing_link_errors

    duplicate_log = validation_log_text(
        {
            "Linux local terminal": "Result:\n\n- Overall: Pass\n- Release impact: none",
            "linux local terminal": "Result:\n\n- Overall: Pass\n- Release impact: none",
        }
    )
    duplicate_log_errors = "\n".join(validate_matrix_text(valid_text, duplicate_log))
    assert "duplicate validation-log anchors" in duplicate_log_errors

    todo_log = validation_log_text(
        {
            env: (
                "Result:\n\n- Overall: TODO pass/fail/blocked"
                if env == "Linux local terminal"
                else required_pass_body(env)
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
                else required_pass_body(env)
            )
            for env in required_environments
        }
    )
    no_pass_errors = "\n".join(validate_matrix_text(valid_text, no_pass_log))
    assert "Evidence section does not record Overall: Pass: linux-local-terminal" in no_pass_errors

    scoped_rows = [valid_required_row(env) for env in required_environments]
    scoped_rows[0] = "| Linux local terminal | Pass | Scoped: F5 unsupported in this terminal | N/A | Pass | Pass | Pass | Pass | Pass | [evidence](validation-log.md#linux-local-terminal) |"
    scoped_missing_errors = "\n".join(validate_matrix_text(matrix_text(scoped_rows), valid_log))
    assert "Scoped cell lacks matching validation-log decision: linux-local-terminal" in scoped_missing_errors

    scoped_table_only_log = validation_log_text(
        {
            env: (
                "Result:\n\n"
                "- Overall: Blocked\n"
                "- Release impact: narrows scope\n\n"
                + matrix_cell_evidence_table("Linux local terminal").replace(
                    "| F-key actions | Pass | physical bytes and matching NoMux/Zellij behavior recorded below |",
                    "| F-key actions | Scoped: F5 unsupported in this terminal | table-only scope text is not enough |",
                )
                if env == "Linux local terminal"
                else required_pass_body(env)
            )
            for env in required_environments
        }
    )
    scoped_table_only_errors = "\n".join(
        validate_matrix_text(matrix_text(scoped_rows), scoped_table_only_log)
    )
    assert "Scoped cell lacks matching validation-log decision: linux-local-terminal" in scoped_table_only_errors

    scoped_log = validation_log_text(
        {
            env: (
                "Result:\n\n"
                "- Overall: Blocked\n"
                "- Release impact: narrows scope\n\n"
                "Decision:\n\n"
                "- Scoped: F5 unsupported in this terminal\n\n"
                + matrix_cell_evidence_table("Linux local terminal").replace(
                    "| F-key actions | Pass | physical bytes and matching NoMux/Zellij behavior recorded below |",
                    "| F-key actions | Scoped: F5 unsupported in this terminal | scope decision recorded above |",
                )
                if env == "Linux local terminal"
                else required_pass_body(env)
            )
            for env in required_environments
        }
    )
    assert_no_errors(validate_matrix_text(matrix_text(scoped_rows), scoped_log))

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
