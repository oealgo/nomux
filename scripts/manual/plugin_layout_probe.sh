#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

placement="top-bottom"
layout="layouts/app-shell-probe.kdl"
session="nomux-app-shell-probe-$$"
timeout_seconds="${NOMUX_PLUGIN_LAYOUT_PROBE_TIMEOUT:-12}"
dry_run=0
self_test=0

usage() {
  cat <<'USAGE'
Usage: scripts/manual/plugin_layout_probe.sh [options]

Run a bounded Zellij layout placement probe for Phase 3.5 app-shell work.
This checks layout placement only: top plugin pane, ordinary terminal panes,
and bottom status pane. It does not prove custom plugin input, mouse events,
dropdown overlays, or focus return.

Options:
  --dry-run             Print the planned bounded probe without launching Zellij.
  --placement <name>    top-bottom, top-only, bottom-only, or floating.
  --session <name>      Override the throwaway Zellij session name.
  --timeout <seconds>   Override timeout; default: 12 or NOMUX_PLUGIN_LAYOUT_PROBE_TIMEOUT.
  --self-test           Verify the probe plan text.
  -h, --help            Show this help.
USAGE
}

layout_for_placement() {
  case "$1" in
    top-bottom)
      printf 'layouts/app-shell-probe.kdl\n'
      ;;
    top-only)
      printf 'layouts/app-shell-probe-top-only.kdl\n'
      ;;
    bottom-only)
      printf 'layouts/app-shell-probe-bottom-only.kdl\n'
      ;;
    floating)
      printf 'layouts/app-shell-probe-floating.kdl\n'
      ;;
    *)
      echo "ERROR: unknown placement: $1" >&2
      echo "valid placements: top-bottom, top-only, bottom-only, floating" >&2
      exit 2
      ;;
  esac
}

checks_for_placement() {
  case "$1" in
    top-bottom)
      printf 'top plugin pane, ordinary terminal panes, bottom status pane\n'
      ;;
    top-only)
      printf 'top plugin pane plus ordinary terminal panes\n'
      ;;
    bottom-only)
      printf 'ordinary terminal panes plus bottom status pane\n'
      ;;
    floating)
      printf 'ordinary terminal panes plus floating plugin overlay\n'
      ;;
  esac
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)
      dry_run=1
      shift
      ;;
    --placement)
      if [[ -z "${2:-}" ]]; then
        echo "ERROR: --placement requires a value" >&2
        exit 2
      fi
      placement="$2"
      shift 2
      ;;
    --session)
      if [[ -z "${2:-}" ]]; then
        echo "ERROR: --session requires a value" >&2
        exit 2
      fi
      session="$2"
      shift 2
      ;;
    --timeout)
      if [[ -z "${2:-}" ]]; then
        echo "ERROR: --timeout requires a value" >&2
        exit 2
      fi
      timeout_seconds="$2"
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

layout="$(layout_for_placement "$placement")"

print_plan() {
  cat <<PLAN
NoMux bounded plugin layout placement probe
scope=layout placement only
session=$session
placement=$placement
layout=$layout
timeout=${timeout_seconds}s
checks: $(checks_for_placement "$placement")
launch: script -qfec 'timeout ${timeout_seconds}s zellij --session ${session} --new-session-with-layout ${layout}' /dev/null
cleanup: zellij delete-session --force $session
PLAN
}

if [[ "$self_test" == "1" ]]; then
  plan="$(print_plan)"
  grep -Fq "top plugin pane" <<<"$plan"
  grep -Fq "bottom status pane" <<<"$plan"
  grep -Fq "layout placement only" <<<"$plan"
  grep -Fq "$layout" <<<"$plan"
  printf 'plugin_layout_probe self-test ok\n'
  printf '%s\n' "$plan"
  exit 0
fi

if [[ ! -f "$layout" ]]; then
  echo "ERROR: missing probe layout: $layout" >&2
  exit 2
fi

if [[ "$dry_run" == "1" ]]; then
  print_plan
  exit 0
fi

if ! command -v zellij >/dev/null 2>&1; then
  echo "ERROR: zellij is required for the plugin layout probe" >&2
  exit 2
fi

if ! command -v script >/dev/null 2>&1; then
  echo "ERROR: script(1) is required to provide a bounded PTY for the probe" >&2
  exit 2
fi

cleanup() {
  zellij delete-session --force "$session" >/dev/null 2>&1 || true
}
trap cleanup EXIT

print_plan
script -qfec "timeout ${timeout_seconds}s zellij --session ${session} --new-session-with-layout ${layout}" /dev/null || true
cleanup

if zellij list-sessions 2>/dev/null | grep -Fq "$session"; then
  echo "ERROR: probe session remains after cleanup: $session" >&2
  exit 1
fi

echo "plugin layout probe complete"
