#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

run_label="Linux local terminal"
nomux_bin="${NOMUX_BIN:-target/debug/nomux}"
dry_run=0
self_test=0

usage() {
  cat <<'USAGE'
Usage: scripts/manual/interactive_validation.sh [options]

Prepare one required human-attached dogfood validation row.

Options:
  --label <name>       Required-row label. See validation_report.sh --list-labels.
  --nomux-bin <path>  NoMux binary under test. Default: NOMUX_BIN or target/debug/nomux.
  --dry-run           Print the plan without appending to docs/validation-log.md.
  --self-test         Run script self-tests.
  -h, --help          Show this help.

This helper does not mark matrix rows as pass. It appends the evidence template,
prints the interactive checklist location, and prints the exact apply/gate
commands to run after a human has filled in the observed results.
USAGE
}

quote_arg() {
  local value="$1"
  if [[ "$value" =~ ^[A-Za-z0-9_./:-]+$ ]]; then
    printf '%s' "$value"
  else
    printf "'%s'" "${value//\'/\'\\\'\'}"
  fi
}

known_label() {
  local candidate="$1"
  scripts/manual/validation_report.sh --list-labels | while IFS= read -r label; do
    [[ "$candidate" == "$label" ]] && exit 0
  done
}

slugify() {
  printf '%s' "$1" \
    | tr '[:upper:]' '[:lower:]' \
    | sed -E 's/[^a-z0-9]+/-/g; s/^-+//; s/-+$//'
}

parse_args() {
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --label)
        if [[ -z "${2:-}" ]]; then
          echo "ERROR: --label requires a value" >&2
          exit 2
        fi
        run_label="$2"
        shift 2
        ;;
      --nomux-bin)
        if [[ -z "${2:-}" ]]; then
          echo "ERROR: --nomux-bin requires a value" >&2
          exit 2
        fi
        nomux_bin="$2"
        shift 2
        ;;
      --dry-run)
        dry_run=1
        shift
        ;;
      --self-test)
        self_test=1
        shift
        ;;
      -h | --help)
        usage
        exit 0
        ;;
      *)
        echo "ERROR: unknown option: $1" >&2
        usage >&2
        exit 2
        ;;
    esac
  done
}

print_plan() {
  local quoted_label
  local quoted_bin
  quoted_label="$(quote_arg "$run_label")"
  quoted_bin="$(quote_arg "$nomux_bin")"

  cat <<PLAN
Interactive NoMux validation
label=$run_label
nomux_bin=$nomux_bin

Run this from the real target terminal, not a non-interactive shell:

1. Build and inspect the target:
   cargo build
   $nomux_bin version
   zellij --version

2. Create an isolated validation state:
   export NOMUX_HOME="\$(mktemp -d)"

3. Append the evidence template:
   scripts/manual/validation_report.sh --label $quoted_label --nomux-bin $quoted_bin --append-log

4. Follow the human checklist:
   scripts/manual/ssh_validation.md

5. Replace every TODO in the appended docs/validation-log.md section with exact observations.
   Record physical bytes and observed behavior for F2/F3/F4/F5/F6/F7/F8/F10.
   Do not mark F-key actions as Pass from bytes alone.

6. Apply the completed evidence to the dogfood matrix:
   scripts/manual/apply_validation_result.py --label $quoted_label --anchor <anchor>

7. Re-run the release gate:
   scripts/manual/release_gate.sh

This helper supports human-attached terminal validation and does not mark matrix rows as pass.
PLAN
}

run_self_test() {
  [[ "$(quote_arg "Linux local terminal")" == "'Linux local terminal'" ]]
  [[ "$(quote_arg "target/debug/nomux")" == "target/debug/nomux" ]]
  [[ "$(slugify "2026-06-02 Linux local terminal")" == "2026-06-02-linux-local-terminal" ]]
  known_label "Linux local terminal"
  ! known_label "Not a required row"
  printf 'interactive_validation self-test ok\n'
  printf 'human-attached terminal validation\n'
  printf 'does not mark matrix rows as pass\n'
}

parse_args "$@"

if [[ "$self_test" == "1" ]]; then
  run_self_test
  exit 0
fi

if ! known_label "$run_label"; then
  {
    echo "ERROR: unknown validation label: $run_label"
    echo "Use one of:"
    scripts/manual/validation_report.sh --list-labels | sed 's/^/  - /'
  } >&2
  exit 2
fi

if [[ "$dry_run" == "1" ]]; then
  print_plan
  exit 0
fi

scripts/manual/validation_report.sh \
  --label "$run_label" \
  --nomux-bin "$nomux_bin" \
  --append-log

printf '\n'
print_plan
