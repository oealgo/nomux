#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

dry_run=0
self_test=0
ssh_host=""
ssh_remote_dir=""

usage() {
  cat <<'USAGE'
Usage: scripts/manual/preflight_validation.sh [options]

Run the repeatable local validation preflight before human-attached dogfood
testing. This does not replace real terminal, SSH, physical F-key,
copy/scrollback, or discoverability validation.

Options:
  --dry-run                 Print commands without running them.
  --ssh-host <host>         Also run bounded SSH smoke against this host.
  --ssh-remote-dir <path>   Remote NoMux repo path for --ssh-host.
  --self-test               Verify the preflight command plan.
  -h, --help                Show this help.
USAGE
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)
      dry_run=1
      shift
      ;;
    --ssh-host)
      if [[ -z "${2:-}" ]]; then
        echo "ERROR: --ssh-host requires a value" >&2
        exit 2
      fi
      ssh_host="$2"
      shift 2
      ;;
    --ssh-remote-dir)
      if [[ -z "${2:-}" ]]; then
        echo "ERROR: --ssh-remote-dir requires a value" >&2
        exit 2
      fi
      ssh_remote_dir="$2"
      shift 2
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

if [[ -n "$ssh_host" && -z "$ssh_remote_dir" ]]; then
  echo "ERROR: --ssh-remote-dir is required with --ssh-host" >&2
  exit 2
fi

commands=(
  "scripts/manual/phase0_validation.sh"
  "scripts/manual/pty_fkey_smoke.py"
  "scripts/manual/pty_program_smoke.py"
  "scripts/manual/nested_mux_smoke.py"
  "scripts/manual/pty_small_terminal_smoke.py"
  "scripts/manual/validation_report.sh --self-test"
  "scripts/manual/interactive_validation.sh --self-test"
  "scripts/manual/apply_validation_result.py --self-test"
  "scripts/manual/plugin_runtime_probe.sh --self-test"
  "scripts/manual/release_gate.sh --self-test"
)

if [[ -n "$ssh_host" ]]; then
  commands+=("scripts/manual/ssh_smoke.py --host $(printf '%q' "$ssh_host") --remote-dir $(printf '%q' "$ssh_remote_dir")")
fi

print_plan() {
  echo "NoMux validation preflight"
  echo "bounded local checks before human-attached validation"
  for command in "${commands[@]}"; do
    printf '%s\n' "$command"
  done
  echo "After this preflight, run scripts/manual/ssh_validation.md in real target terminals."
}

run_step() {
  local printable="$1"
  shift
  printf '\n$ %s\n' "$printable"
  "$@"
}

if [[ "$self_test" == "1" ]]; then
  plan="$(print_plan)"
  grep -Fq "scripts/manual/phase0_validation.sh" <<<"$plan"
  grep -Fq "scripts/manual/pty_fkey_smoke.py" <<<"$plan"
  grep -Fq "scripts/manual/pty_program_smoke.py" <<<"$plan"
  grep -Fq "scripts/manual/nested_mux_smoke.py" <<<"$plan"
  grep -Fq "scripts/manual/pty_small_terminal_smoke.py" <<<"$plan"
  grep -Fq "scripts/manual/validation_report.sh --self-test" <<<"$plan"
  grep -Fq "scripts/manual/interactive_validation.sh --self-test" <<<"$plan"
  grep -Fq "scripts/manual/apply_validation_result.py --self-test" <<<"$plan"
  grep -Fq "scripts/manual/plugin_runtime_probe.sh --self-test" <<<"$plan"
  grep -Fq "scripts/manual/release_gate.sh --self-test" <<<"$plan"
  grep -Fq "human-attached validation" <<<"$plan"
  printf 'preflight_validation self-test ok\n'
  exit 0
fi

if [[ "$dry_run" == "1" ]]; then
  print_plan
  exit 0
fi

print_plan
run_step "scripts/manual/phase0_validation.sh" scripts/manual/phase0_validation.sh
run_step "scripts/manual/pty_fkey_smoke.py" scripts/manual/pty_fkey_smoke.py
run_step "scripts/manual/pty_program_smoke.py" scripts/manual/pty_program_smoke.py
run_step "scripts/manual/nested_mux_smoke.py" scripts/manual/nested_mux_smoke.py
run_step "scripts/manual/pty_small_terminal_smoke.py" scripts/manual/pty_small_terminal_smoke.py
run_step "scripts/manual/validation_report.sh --self-test" scripts/manual/validation_report.sh --self-test
run_step "scripts/manual/interactive_validation.sh --self-test" scripts/manual/interactive_validation.sh --self-test
run_step "scripts/manual/apply_validation_result.py --self-test" scripts/manual/apply_validation_result.py --self-test
run_step "scripts/manual/plugin_runtime_probe.sh --self-test" scripts/manual/plugin_runtime_probe.sh --self-test
run_step "scripts/manual/release_gate.sh --self-test" scripts/manual/release_gate.sh --self-test
if [[ -n "$ssh_host" ]]; then
  run_step \
    "scripts/manual/ssh_smoke.py --host $(printf '%q' "$ssh_host") --remote-dir $(printf '%q' "$ssh_remote_dir")" \
    scripts/manual/ssh_smoke.py --host "$ssh_host" --remote-dir "$ssh_remote_dir"
fi

cat <<'NEXT'

Preflight complete.
Still required: fill the real terminal/SSH/nested-mux rows using scripts/manual/ssh_validation.md,
then run scripts/manual/release_gate.sh before any release-ready claim.
NEXT
