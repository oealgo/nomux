#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

matrix="${1:-docs/dogfood-matrix.md}"

if [[ ! -f "$matrix" ]]; then
  echo "ERROR: dogfood matrix not found: $matrix" >&2
  exit 2
fi

incomplete="$(
  awk '
    BEGIN { in_table = 0 }
    /^\| Environment \|/ { in_table = 1; next }
    in_table && /^\| ---/ { next }
    in_table && /^\|/ {
      if ($0 ~ /TODO|Not run/) {
        print
      }
      next
    }
    in_table { exit }
  ' "$matrix"
)"

if [[ -n "$incomplete" ]]; then
  echo "Release gate: blocked by incomplete dogfood matrix rows." >&2
  echo "Each required cell must be Pass or have an explicit scope decision recorded in docs/validation-log.md." >&2
  printf '%s\n' "$incomplete" >&2
  exit 1
fi

echo "Release gate: dogfood matrix has no TODO or Not run cells."
