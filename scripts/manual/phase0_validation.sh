#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

tmp_home="$(mktemp -d)"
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
}
trap cleanup EXIT

run() {
  printf '\n$ %s\n' "$*"
  "$@"
}

echo "NoMux non-interactive validation"
echo "repo: $repo_root"
echo "NOMUX_HOME: $tmp_home"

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
run env NOMUX_HOME="$tmp_home" target/debug/nomux command pick --query test
run env NOMUX_HOME="$tmp_home" target/debug/nomux command pick --query zzz
run env NOMUX_HOME="$tmp_home" target/debug/nomux preset list
run env NOMUX_HOME="$tmp_home" target/debug/nomux palette --query split
run env NOMUX_HOME="$tmp_home" target/debug/nomux palette --query logs
run env NOMUX_HOME="$tmp_home" target/debug/nomux palette --query commands
run env NOMUX_HOME="$tmp_home" target/debug/nomux help palette
run env NOMUX_HOME="$tmp_home" target/debug/nomux action bar --width 40
run env NOMUX_HOME="$tmp_home" target/debug/nomux action bar --width 40 --ascii

run env NOMUX_HOME="$tmp_home" target/debug/nomux new --layout dev --detach phase0-dev
if env NOMUX_HOME="$tmp_home" target/debug/nomux new --layout dev --detach phase0-dev; then
  echo "ERROR: duplicate workspace creation unexpectedly succeeded" >&2
  exit 1
else
  echo "Duplicate workspace rejected as expected."
fi
run env NOMUX_HOME="$tmp_home" target/debug/nomux start monitor --detach
run env NOMUX_HOME="$tmp_home" target/debug/nomux sessions
run env NOMUX_HOME="$tmp_home" target/debug/nomux palette --query phase0-dev
run env NOMUX_HOME="$tmp_home" target/debug/nomux kill phase0-dev --yes
monitor_backend="$(
  env NOMUX_HOME="$tmp_home" target/debug/nomux sessions \
    | awk -F '\t' '$1 == "monitor" { print $4; exit }'
)"
if [[ -n "$monitor_backend" ]] && command -v zellij >/dev/null 2>&1; then
  run zellij kill-session "$monitor_backend"
  run env NOMUX_HOME="$tmp_home" target/debug/nomux sessions
  run env NOMUX_HOME="$tmp_home" target/debug/nomux cleanup monitor --yes
else
  echo "Skipping external stale-metadata cleanup check; monitor backend session not found or zellij unavailable."
  run env NOMUX_HOME="$tmp_home" target/debug/nomux kill monitor --yes
fi
run env NOMUX_HOME="$tmp_home" target/debug/nomux sessions

echo
echo "Non-interactive validation complete."
echo "Still required: attached terminal validation from scripts/manual/ssh_validation.md and docs/dogfood-matrix.md."
