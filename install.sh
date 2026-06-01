#!/usr/bin/env sh
set -eu

repo_url="${NOMUX_INSTALL_REPO:-https://github.com/oldrichsmejkal/nomux.git}"
dry_run=0

usage() {
  cat <<'USAGE'
Usage: install.sh [--dry-run]

Installs NoMux with Cargo:
  cargo install --git https://github.com/oldrichsmejkal/nomux.git --locked --force nomux

Environment:
  NOMUX_INSTALL_REPO  Override the Git repository URL.
USAGE
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --dry-run)
      dry_run=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

run() {
  printf '+ %s\n' "$*"
  if [ "$dry_run" -eq 0 ]; then
    "$@"
  fi
}

need() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "ERROR: missing required command: $1" >&2
    return 1
  fi
}

need cargo
need git

echo "Installing NoMux from $repo_url"
run cargo install --git "$repo_url" --locked --force nomux

if command -v zellij >/dev/null 2>&1; then
  echo "Found $(zellij --version 2>/dev/null || printf 'zellij')."
else
  cat >&2 <<'MSG'

NoMux installed, but Zellij was not found on PATH.
NoMux uses Zellij as its backend. Install it with your package manager or Cargo, for example:
  brew install zellij
  cargo install zellij
MSG
fi

cat <<'NEXT'

Next:
  nomux doctor
  nomux
NEXT
