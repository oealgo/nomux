#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

validation_timeout="${NOMUX_VALIDATION_TIMEOUT:-60}"
validation_lock="${NOMUX_VALIDATION_LOCK_DIR:-${TMPDIR:-/tmp}/nomux-manual-validation.lock}"
tmp_home="$(mktemp -d)"

release_validation_lock() {
  rmdir "$validation_lock" 2>/dev/null || true
}

acquire_validation_lock() {
  local timeout_seconds="${NOMUX_VALIDATION_LOCK_TIMEOUT:-30}"
  local waited=0

  while ! mkdir "$validation_lock" 2>/dev/null; do
    if [[ "$waited" -ge "$timeout_seconds" ]]; then
      echo "ERROR: another NoMux validation appears to be running: $validation_lock" >&2
      echo "Wait for it to finish, or remove the lock if no validation process is alive." >&2
      rm -rf "$tmp_home"
      exit 2
    fi
    sleep 1
    waited=$((waited + 1))
  done
}

existing_nomux_sessions() {
  if command -v zellij >/dev/null 2>&1; then
    zellij list-sessions --no-formatting 2>/dev/null \
      | awk '$1 ~ /^nomux-/ { print $1 }'
  fi
}

acquire_validation_lock
preexisting_sessions="$(existing_nomux_sessions)"
if [[ -n "$preexisting_sessions" && "${NOMUX_VALIDATION_ALLOW_EXISTING_NOMUX_SESSIONS:-}" != "1" ]]; then
  echo "ERROR: pre-existing nomux-* Zellij sessions would contaminate validation:" >&2
  printf '%s\n' "$preexisting_sessions" >&2
  echo "Kill them first with: zellij kill-session <name>" >&2
  echo "Or set NOMUX_VALIDATION_ALLOW_EXISTING_NOMUX_SESSIONS=1 to record a contaminated run intentionally." >&2
  release_validation_lock
  rm -rf "$tmp_home"
  exit 1
fi

run_with_timeout() {
  local seconds="$1"
  shift
  if [[ "${NOMUX_VALIDATION_FORCE_PYTHON_TIMEOUT:-}" != "1" ]] && command -v timeout >/dev/null 2>&1; then
    timeout "$seconds" "$@"
  elif [[ "${NOMUX_VALIDATION_FORCE_PYTHON_TIMEOUT:-}" != "1" ]] && command -v gtimeout >/dev/null 2>&1; then
    gtimeout "$seconds" "$@"
  elif command -v python3 >/dev/null 2>&1; then
    python3 - "$seconds" "$@" <<'PY'
import subprocess
import sys

seconds = float(sys.argv[1])
command = sys.argv[2:]
try:
    completed = subprocess.run(command, timeout=seconds)
except subprocess.TimeoutExpired:
    print(f"timeout: command exceeded {seconds:g}s: {' '.join(command)}", file=sys.stderr)
    sys.exit(124)
sys.exit(completed.returncode)
PY
  else
    echo "ERROR: install GNU timeout, gtimeout, or python3 to run bounded validation commands." >&2
    return 127
  fi
}

cleanup() {
  NOMUX_HOME="$tmp_home" target/debug/nomux sessions >/tmp/nomux-validation-sessions.$$ 2>/dev/null || true
  if grep -q '^phase0-dev[[:space:]]' /tmp/nomux-validation-sessions.$$ 2>/dev/null; then
    NOMUX_HOME="$tmp_home" target/debug/nomux kill phase0-dev --yes >/dev/null 2>&1 || true
  fi
  if grep -q '^monitor[[:space:]]' /tmp/nomux-validation-sessions.$$ 2>/dev/null; then
    NOMUX_HOME="$tmp_home" target/debug/nomux kill monitor --yes >/dev/null 2>&1 || true
  fi
  rm -f /tmp/nomux-validation-sessions.$$
  rm -rf "$tmp_home"
  release_validation_lock
}
trap cleanup EXIT

run() {
  printf '\n$ %s\n' "$*"
  run_with_timeout "$validation_timeout" "$@"
}

expect_success_contains() {
  local expected="$1"
  shift
  printf '\n$ %s\n' "$*"
  local output
  output="$(run_with_timeout "$validation_timeout" "$@" 2>&1)"
  printf '%s\n' "$output"
  if ! grep -Fq "$expected" <<<"$output"; then
    echo "ERROR: expected output to contain: $expected" >&2
    exit 1
  fi
}

expect_failure_contains() {
  local expected="$1"
  shift
  printf '\n$ %s\n' "$*"
  local output
  local status
  set +e
  output="$(run_with_timeout "$validation_timeout" "$@" 2>&1)"
  status=$?
  set -e
  printf '%s\n' "$output"
  if [[ "$status" -eq 0 ]]; then
    echo "ERROR: expected command to fail" >&2
    exit 1
  fi
  if ! grep -Fq "$expected" <<<"$output"; then
    echo "ERROR: expected failure output to contain: $expected" >&2
    exit 1
  fi
}

echo "NoMux non-interactive validation"
echo "repo: $repo_root"
echo "NOMUX_HOME: $tmp_home"
echo "timeout: ${validation_timeout}s"

run cargo build
run target/debug/nomux version
run env NOMUX_HOME="$tmp_home" target/debug/nomux doctor
run env NOMUX_HOME="$tmp_home" NO_COLOR=1 TERM=dumb target/debug/nomux doctor

mkdir -p "$tmp_home"
cat >"$tmp_home/config.toml" <<'CONFIG'
[ui]
unicode = "ascii"

[[saved_commands]]
name = "tests"
command = "cargo test"

[[pane_presets]]
name = "logs"
command = "tail -f app.log"
CONFIG

run env NOMUX_HOME="$tmp_home" target/debug/nomux
run env NOMUX_HOME="$tmp_home" target/debug/nomux layout list
run env NOMUX_HOME="$tmp_home" target/debug/nomux layout preview dev
run env NOMUX_HOME="$tmp_home" target/debug/nomux command list
expect_success_contains "tests	cargo test" env NOMUX_HOME="$tmp_home" target/debug/nomux command pick --query test
expect_success_contains "No saved commands matched query zzz." env NOMUX_HOME="$tmp_home" target/debug/nomux command pick --query zzz
run env NOMUX_HOME="$tmp_home" target/debug/nomux preset list
expect_success_contains "action	split-right" env NOMUX_HOME="$tmp_home" target/debug/nomux palette --query split
expect_success_contains "preset	logs" env NOMUX_HOME="$tmp_home" target/debug/nomux palette --query logs
expect_success_contains "help	commands" env NOMUX_HOME="$tmp_home" target/debug/nomux palette --query commands
run env NOMUX_HOME="$tmp_home" target/debug/nomux help palette
expect_success_contains "copy and scrollback" env NOMUX_HOME="$tmp_home" target/debug/nomux help terminal
run env NOMUX_HOME="$tmp_home" target/debug/nomux action bar --width 40
run env NOMUX_HOME="$tmp_home" target/debug/nomux action bar --width 40 --ascii
expect_failure_contains "pane actions must be run inside an attached Zellij client" env NOMUX_HOME="$tmp_home" target/debug/nomux action close-pane
expect_failure_contains "pane actions must be run inside an attached Zellij client" env NOMUX_HOME="$tmp_home" target/debug/nomux action detach

bad_config_home="$(mktemp -d)"
printf '[ui\nunicode = "ascii"\n' >"$bad_config_home/config.toml"
expect_failure_contains "$bad_config_home/config.toml" env NOMUX_HOME="$bad_config_home" target/debug/nomux sessions
rm -rf "$bad_config_home"

run env NOMUX_HOME="$tmp_home" target/debug/nomux new --layout dev --detach phase0-dev
expect_failure_contains "workspace phase0-dev already exists" env NOMUX_HOME="$tmp_home" target/debug/nomux new --layout dev --detach phase0-dev
run env NOMUX_HOME="$tmp_home" target/debug/nomux start monitor --detach
run env NOMUX_HOME="$tmp_home" target/debug/nomux sessions
expect_success_contains "session	phase0-dev" env NOMUX_HOME="$tmp_home" target/debug/nomux palette --query phase0-dev
expect_failure_contains "still running" env NOMUX_HOME="$tmp_home" target/debug/nomux cleanup phase0-dev --yes
expect_failure_contains "unsupported action" env ZELLIJ=0 NOMUX_HOME="$tmp_home" target/debug/nomux action --workspace phase0-dev detach
run env NOMUX_HOME="$tmp_home" target/debug/nomux kill phase0-dev --yes
monitor_backend="$(
  env NOMUX_HOME="$tmp_home" target/debug/nomux sessions \
    | awk -F '\t' '$1 == "monitor" { print $4; exit }'
)"
if [[ -n "$monitor_backend" ]] && command -v zellij >/dev/null 2>&1; then
  run zellij kill-session "$monitor_backend"
  expect_success_contains "monitor	stale" env NOMUX_HOME="$tmp_home" target/debug/nomux sessions
  run env NOMUX_HOME="$tmp_home" target/debug/nomux cleanup monitor --yes
else
  echo "Skipping external stale-metadata cleanup check; monitor backend session not found or zellij unavailable."
  run env NOMUX_HOME="$tmp_home" target/debug/nomux kill monitor --yes
fi
run env NOMUX_HOME="$tmp_home" target/debug/nomux sessions

echo
echo "Non-interactive validation complete."
echo "Still required: attached terminal validation from scripts/manual/ssh_validation.md and docs/dogfood-matrix.md."
echo "Before release-ready claims, run scripts/manual/release_gate.sh after updating docs/dogfood-matrix.md."
