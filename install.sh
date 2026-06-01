#!/usr/bin/env sh
set -eu

repo_slug="${NOMUX_REPO:-oldrichsmejkal/nomux}"
repo_url="${NOMUX_INSTALL_REPO:-https://github.com/${repo_slug}.git}"
version="${NOMUX_VERSION:-latest}"
bin_dir="${NOMUX_BIN_DIR:-$HOME/.local/bin}"
dry_run=0
from_source=0

usage() {
  cat <<'USAGE'
Usage: install.sh [options]

Installs the prebuilt NoMux binary from GitHub Releases.

Options:
  --bin-dir <dir>   Install directory. Default: $HOME/.local/bin
  --version <tag>   Release tag to install, for example v0.1.0. Default: latest
  --from-source     Build with Cargo instead of downloading a release binary
  --dry-run         Print what would happen without changing files
  -h, --help        Show this help

Environment:
  NOMUX_BIN_DIR       Install directory.
  NOMUX_VERSION       Release tag, or "latest".
  NOMUX_REPO          GitHub repo slug. Default: oldrichsmejkal/nomux.
  NOMUX_INSTALL_REPO  Git repository URL for --from-source.
USAGE
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --bin-dir)
      if [ "$#" -lt 2 ]; then
        echo "ERROR: --bin-dir needs a value" >&2
        exit 2
      fi
      bin_dir="$2"
      shift 2
      ;;
    --version)
      if [ "$#" -lt 2 ]; then
        echo "ERROR: --version needs a value" >&2
        exit 2
      fi
      version="$2"
      shift 2
      ;;
    --from-source)
      from_source=1
      shift
      ;;
    --dry-run)
      dry_run=1
      shift
      ;;
    -h|--help)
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

say_run() {
  printf '+ %s\n' "$*"
}

run() {
  say_run "$@"
  if [ "$dry_run" -eq 0 ]; then
    "$@"
  fi
}

need() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "ERROR: missing required command: $1" >&2
    exit 1
  fi
}

detect_target() {
  os="$(uname -s)"
  arch="$(uname -m)"

  case "$os:$arch" in
    Linux:x86_64|Linux:amd64)
      printf 'x86_64-unknown-linux-gnu'
      ;;
    Darwin:x86_64|Darwin:amd64)
      printf 'x86_64-apple-darwin'
      ;;
    Darwin:arm64|Darwin:aarch64)
      printf 'aarch64-apple-darwin'
      ;;
    *)
      cat >&2 <<MSG
ERROR: unsupported platform: $os $arch

NoMux release binaries are currently published for:
  x86_64-unknown-linux-gnu
  x86_64-apple-darwin
  aarch64-apple-darwin

For this platform, build from source with:
  curl -fsSL https://raw.githubusercontent.com/${repo_slug}/main/install.sh | sh -s -- --from-source
MSG
      exit 1
      ;;
  esac
}

download() {
  url="$1"
  out="$2"
  if command -v curl >/dev/null 2>&1; then
    run curl -fL "$url" -o "$out"
  elif command -v wget >/dev/null 2>&1; then
    run wget -O "$out" "$url"
  else
    echo "ERROR: install curl or wget to download NoMux." >&2
    exit 1
  fi
}

install_from_source() {
  need cargo
  need git
  echo "Building and installing NoMux from source."
  run cargo install --git "$repo_url" --locked --force nomux
}

install_release_binary() {
  need uname
  need tar

  target="$(detect_target)"
  asset="nomux-${target}.tar.gz"
  if [ "$version" = "latest" ]; then
    url="https://github.com/${repo_slug}/releases/latest/download/${asset}"
  else
    url="https://github.com/${repo_slug}/releases/download/${version}/${asset}"
  fi

  echo "Installing NoMux release binary for ${target}."
  echo "Source: ${url}"
  run mkdir -p "$bin_dir"

  tmp_dir="$(mktemp -d 2>/dev/null || mktemp -d -t nomux-install)"
  trap 'rm -rf "$tmp_dir"' EXIT INT TERM
  archive="${tmp_dir}/${asset}"

  if ! download "$url" "$archive"; then
    cat >&2 <<MSG

ERROR: could not download a NoMux release binary for ${target}.

Check that a GitHub Release exists for ${repo_slug} and includes:
  ${asset}

If you are testing an unreleased commit, build from source with:
  curl -fsSL https://raw.githubusercontent.com/${repo_slug}/main/install.sh | sh -s -- --from-source
MSG
    exit 1
  fi
  run tar -xzf "$archive" -C "$tmp_dir"
  run install -m 755 "${tmp_dir}/nomux" "${bin_dir}/nomux"

  echo "Installed ${bin_dir}/nomux"
}

if [ "$from_source" -eq 1 ]; then
  install_from_source
else
  install_release_binary
fi

if command -v zellij >/dev/null 2>&1; then
  echo "Found $(zellij --version 2>/dev/null || printf 'zellij')."
else
  cat >&2 <<'MSG'

NoMux is installed, but Zellij was not found on PATH.
NoMux uses Zellij as its backend. Install Zellij with your package manager, for example:
  brew install zellij
MSG
fi

case ":$PATH:" in
  *":$bin_dir:"*) ;;
  *)
    cat <<MSG

Note: ${bin_dir} is not currently on PATH.
Add it to your shell profile so the nomux command is available everywhere.
MSG
    ;;
esac

cat <<'NEXT'

Next:
  nomux doctor
  nomux
NEXT
