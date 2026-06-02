#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

plugin_dir="plugins/nomux-app-shell"
target="wasm32-wasip1"
artifact="${plugin_dir}/target/${target}/release/nomux_app_shell.wasm"
dry_run=0
self_test=0
skip_build=0

usage() {
  cat <<'USAGE'
Usage: scripts/manual/plugin_runtime_probe.sh [options]

Build and launch the NoMux app-shell plugin spike from a real attached Zellij
client. This prepares Phase 3.5B runtime evidence, but it does not prove human
observations by itself; record the checklist results in docs/validation-log.md.

Options:
  --dry-run      Print the exact build and launch plan without running it.
  --skip-build   Reuse the existing plugin artifact.
  --self-test    Verify the probe plan text.
  -h, --help     Show this help.
USAGE
}

print_plan() {
  cat <<PLAN
NoMux plugin attached runtime probe
scope=attached Zellij client input/focus/resize preparation
plugin_dir=$plugin_dir
target=$target
artifact=$artifact
build: cargo build --manifest-path $plugin_dir/Cargo.toml --target $target --release
launch: zellij action start-or-reload-plugin file:$artifact
checklist: scripts/manual/plugin_mouse_probe.md
validation: record results in docs/validation-log.md
note: this helper does not prove human observations; it only builds and launches the probe.
PLAN
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)
      dry_run=1
      shift
      ;;
    --skip-build)
      skip_build=1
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

if [[ "$self_test" == "1" ]]; then
  plan="$(print_plan)"
  grep -Fq "attached Zellij client" <<<"$plan"
  grep -Fq "cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release" <<<"$plan"
  grep -Fq "start-or-reload-plugin" <<<"$plan"
  grep -Fq "plugin_mouse_probe.md" <<<"$plan"
  grep -Fq "does not prove human observations" <<<"$plan"
  printf 'plugin_runtime_probe self-test ok\n'
  printf '%s\n' "$plan"
  exit 0
fi

if [[ "$dry_run" == "1" ]]; then
  print_plan
  exit 0
fi

if [[ ! -d "$plugin_dir" ]]; then
  echo "ERROR: missing plugin directory: $plugin_dir" >&2
  exit 2
fi

if ! command -v zellij >/dev/null 2>&1; then
  echo "ERROR: zellij is required for the plugin runtime probe" >&2
  exit 2
fi

if [[ "$skip_build" != "1" ]]; then
  rustup target add "$target"
  cargo build --manifest-path "$plugin_dir/Cargo.toml" --target "$target" --release
fi

if [[ ! -f "$artifact" ]]; then
  echo "ERROR: missing plugin artifact: $artifact" >&2
  echo "Run: cargo build --manifest-path $plugin_dir/Cargo.toml --target $target --release" >&2
  exit 2
fi

print_plan

if [[ -z "${ZELLIJ:-}" && -z "${ZELLIJ_SESSION_NAME:-}" ]]; then
  cat >&2 <<BLOCKED
BLOCKED: not inside an attached Zellij client.
Open a real terminal, attach or start a Zellij session, then run:
  scripts/manual/plugin_runtime_probe.sh --skip-build

Then complete:
  scripts/manual/plugin_mouse_probe.md
BLOCKED
  exit 1
fi

zellij action start-or-reload-plugin "file:$artifact"
cat <<NEXT
Plugin launch command returned.
Now complete scripts/manual/plugin_mouse_probe.md and record Pass/Fail/Blocked
evidence in docs/validation-log.md.
NEXT
