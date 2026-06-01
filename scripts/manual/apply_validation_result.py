#!/usr/bin/env python3
"""Apply a completed validation-log section to docs/dogfood-matrix.md.

This helper only updates required human dogfood rows. It reads the generated
Matrix Cell Evidence table from a validation-log section and replaces the
matching matrix row with those results plus a link to the evidence section.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path


EXPECTED_COLUMNS = [
    "Environment",
    "Core create/reconnect",
    "F-key actions",
    "SSH/nested reconnect",
    "Full-screen programs",
    "Small terminal",
    "Copy/scrollback",
    "Evidence link",
]
MATRIX_CELL_COLUMNS = EXPECTED_COLUMNS[1:-1]
REQUIRED_ENVIRONMENTS = [
    "Linux local terminal",
    "macOS Terminal.app",
    "iTerm2",
    "VS Code integrated terminal",
    "Basic xterm-compatible terminal",
    "SSH to Linux host",
    "Existing tmux session",
    "Existing Zellij session",
]


def slugify(value: str) -> str:
    lowered = value.lower()
    slug = re.sub(r"[^a-z0-9]+", "-", lowered)
    return slug.strip("-")


def cells(line: str) -> list[str]:
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def is_required_label(label: str) -> bool:
    return label in REQUIRED_ENVIRONMENTS


def section_by_anchor(text: str, anchor: str) -> str | None:
    current_anchor: str | None = None
    current_lines: list[str] = []

    for line in text.splitlines():
        if line.startswith("## "):
            if current_anchor == anchor:
                return "\n".join(current_lines).strip()
            current_anchor = slugify(line[3:].strip())
            current_lines = []
        elif current_anchor is not None:
            current_lines.append(line)

    if current_anchor == anchor:
        return "\n".join(current_lines).strip()
    return None


def matrix_cell_evidence(section: str) -> dict[str, str]:
    evidence: dict[str, str] = {}
    for line in section.splitlines():
        if not line.startswith("|"):
            continue
        row = cells(line)
        if len(row) < 3:
            continue
        if row[0] in {"Matrix cell", "---"} or re.fullmatch(r":?-{3,}:?", row[0]):
            continue
        if row[0] in MATRIX_CELL_COLUMNS:
            evidence[row[0]] = row[1]
    return evidence


def section_is_applyable(section: str) -> list[str]:
    errors: list[str] = []
    if "TODO" in section:
        errors.append("validation section still contains TODO")
    if re.search(r"(?m)^-\s*\[\s\]\s+", section):
        errors.append("validation section still contains unchecked checklist items")
    if not re.search(r"(?im)^-\s*Overall:\s*(Pass|Blocked)\b", section):
        errors.append("validation section must record Overall: Pass or Overall: Blocked")
    return errors


def matrix_row(label: str, anchor: str, evidence: dict[str, str]) -> str:
    missing = [column for column in MATRIX_CELL_COLUMNS if column not in evidence]
    if missing:
        raise ValueError("missing Matrix Cell Evidence rows: " + ", ".join(missing))

    values = [evidence[column] for column in MATRIX_CELL_COLUMNS]
    return f"| {label} | {' | '.join(values)} | [validation evidence](validation-log.md#{anchor}) |"


def replace_matrix_row(matrix_text: str, label: str, new_row: str) -> tuple[str, bool]:
    lines = matrix_text.splitlines()
    changed = False
    for index, line in enumerate(lines):
        if not line.startswith("|"):
            continue
        row = cells(line)
        if row and row[0] == label:
            lines[index] = new_row
            changed = True
            break
    return "\n".join(lines) + ("\n" if matrix_text.endswith("\n") else ""), changed


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--label", help="required dogfood matrix row label")
    parser.add_argument("--anchor", help="validation-log section anchor")
    parser.add_argument("--matrix", default="docs/dogfood-matrix.md", help="matrix file to update")
    parser.add_argument(
        "--validation-log",
        default="docs/validation-log.md",
        help="validation log containing the completed section",
    )
    parser.add_argument("--dry-run", action="store_true", help="print the replacement row without writing")
    parser.add_argument("--self-test", action="store_true", help="run parser self-tests")
    return parser.parse_args()


def run_self_test() -> None:
    section = """
Result:

- Overall: Pass

Matrix Cell Evidence:

| Matrix cell | Result | Evidence summary |
| --- | --- | --- |
| Core create/reconnect | Pass | done |
| F-key actions | Scoped: F5 unsupported | scoped |
| SSH/nested reconnect | N/A | local row |
| Full-screen programs | Pass | done |
| Small terminal | Pass | done |
| Copy/scrollback | Pass | done |
"""
    evidence = matrix_cell_evidence(section)
    assert evidence["Core create/reconnect"] == "Pass"
    assert evidence["F-key actions"] == "Scoped: F5 unsupported"
    assert section_is_applyable(section) == []
    row = matrix_row("Linux local terminal", "linux-local-terminal", evidence)
    assert row.startswith("| Linux local terminal | Pass | Scoped: F5 unsupported | N/A |")

    matrix = "| Environment | Core create/reconnect | F-key actions | SSH/nested reconnect | Full-screen programs | Small terminal | Copy/scrollback | Evidence link |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n| Linux local terminal | Not run | Not run | N/A | Not run | Not run | Not run | TODO |\n"
    updated, changed = replace_matrix_row(matrix, "Linux local terminal", row)
    assert changed
    assert "Scoped: F5 unsupported" in updated
    assert section_is_applyable(section + "\n- [ ] unfinished\n") == [
        "validation section still contains unchecked checklist items"
    ]
    print("apply_validation_result self-test ok")


def main() -> int:
    args = parse_args()
    if args.self_test:
        run_self_test()
        return 0

    if not args.label or not args.anchor:
        print("ERROR: --label and --anchor are required unless --self-test is used", file=sys.stderr)
        return 2

    if not is_required_label(args.label):
        print(f"ERROR: unknown required validation label: {args.label}", file=sys.stderr)
        return 2

    matrix_path = Path(args.matrix)
    validation_log_path = Path(args.validation_log)
    matrix_text = matrix_path.read_text(encoding="utf-8")
    validation_text = validation_log_path.read_text(encoding="utf-8")

    section = section_by_anchor(validation_text, args.anchor)
    if section is None:
        print(f"ERROR: validation-log anchor not found: {args.anchor}", file=sys.stderr)
        return 1

    errors = section_is_applyable(section)
    if errors:
        for error in errors:
            print(f"ERROR: {error}", file=sys.stderr)
        return 1

    evidence = matrix_cell_evidence(section)
    try:
        row = matrix_row(args.label, args.anchor, evidence)
    except ValueError as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 1

    updated, changed = replace_matrix_row(matrix_text, args.label, row)
    if not changed:
        print(f"ERROR: matrix row not found: {args.label}", file=sys.stderr)
        return 1

    if args.dry_run:
        print(row)
        return 0

    matrix_path.write_text(updated, encoding="utf-8")
    print(f"Updated {args.label} in {matrix_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
