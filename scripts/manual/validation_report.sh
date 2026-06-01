#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

nomux_bin="${NOMUX_BIN:-target/debug/nomux}"
run_label="${NOMUX_VALIDATION_LABEL:-manual validation}"

command_output() {
  local label="$1"
  shift
  printf '### %s\n\n' "$label"
  printf '```text\n'
  if "$@" 2>&1; then
    :
  else
    printf 'command exited non-zero: %s\n' "$*"
  fi
  printf '```\n\n'
}

print_env_value() {
  local name="$1"
  local value="${!name-}"
  if [[ -n "$value" ]]; then
    printf -- '- `%s`: `%s`\n' "$name" "$value"
  else
    printf -- '- `%s`: unset\n' "$name"
  fi
}

cat <<REPORT
## $(date +%F) ${run_label}

Result:

- Overall: TODO pass/fail/blocked
- Release impact: TODO none/blocks MVP/narrows scope
- Follow-up issue or commit: TODO

Environment:

- Local time: $(date '+%Y-%m-%d %H:%M:%S %Z')
- UTC time: $(date -u '+%Y-%m-%d %H:%M:%S UTC')
- OS: $(uname -a)
- Shell: ${SHELL:-unknown}
- Working directory: $repo_root
- NoMux commit: $(git rev-parse --short HEAD 2>/dev/null || printf 'unknown')
- NoMux binary: $nomux_bin
$(print_env_value TERM)
$(print_env_value COLORTERM)
$(print_env_value NO_COLOR)
$(print_env_value SSH_CONNECTION)
$(print_env_value TMUX)
$(print_env_value ZELLIJ)
$(print_env_value NOMUX_HOME)

Command Evidence:

REPORT

command_output "git status" git status --short --branch
command_output "NoMux version" "$nomux_bin" version
command_output "Zellij version" zellij --version
command_output "NoMux doctor" "$nomux_bin" doctor
command_output "NoMux sessions before cleanup" "$nomux_bin" sessions

cat <<'REPORT'
Manual Checklist:

- [ ] Fresh no-session path is understandable.
- [ ] Running `nomux` reconnects or shows running workspaces clearly.
- [ ] Action help/bar is visible inside the workspace.
- [ ] Printable keys are delivered to pane programs and not captured globally.
- [ ] Physical F-key byte evidence is recorded for F2/F3/F4/F5/F6/F7/F8/F10.
- [ ] `F2` bytes and behavior: opens a new shell pane.
- [ ] `F3` bytes and behavior: splits right.
- [ ] `F4` bytes and behavior: splits down.
- [ ] `F5` bytes and behavior: rename flow is understandable.
- [ ] `F6` bytes and behavior: close behavior is clear and does not confuse close with detach.
- [ ] `F7` bytes and behavior: focuses the next pane.
- [ ] `F8` bytes and behavior: toggles zoom.
- [ ] `F10` bytes and behavior: detaches without killing the workspace.
- [ ] Reconnect after detach works.
- [ ] SSH reconnect after disconnect works.
- [ ] Existing tmux behavior is usable or clearly degraded.
- [ ] Existing Zellij behavior is usable or clearly degraded.
- [ ] Small terminal display remains legible.
- [ ] Terminal copy and scrollback fallback are usable.
- [ ] `nvim` keys are not stolen.
- [ ] `less` keys are not stolen.
- [ ] `htop` keys are not stolen.
- [ ] REPL keys are not stolen.
- [ ] AI CLI keys are not stolen, if tested.
- [ ] Saved command pane opens from an attached workspace.
- [ ] Pane preset opens from an attached workspace.
- [ ] Destructive operations explain confirmation and consequences.

Physical Key Sequence Evidence:

```text
TODO run scripts/manual/function_key_probe.py in the target terminal and paste the table here.
Capture location: outside NoMux / inside NoMux pane / SSH / tmux / nested Zellij
Terminal app/version: TODO
Transport path: local / SSH / tmux / Zellij / nested
stty -a: TODO
terminfo: TODO paste `infocmp "$TERM"` or `tput kf2 kf3 kf4 kf5 kf6 kf7 kf8 kf10 | od -An -tx1 -c`
Note: byte evidence alone is not a pass; record matching NoMux/Zellij behavior too.
```

Observed Confusion:

- TODO

Failures:

- TODO include command, observed output, expected output, terminal, and whether it blocks MVP.

Cleanup Evidence:

```text
TODO paste final `nomux sessions` output and cleanup commands.
```

Decision:

- TODO pass validation / fix before release / explicitly narrow MVP scope.

REPORT
