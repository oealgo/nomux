#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

nomux_bin="${NOMUX_BIN:-target/debug/nomux}"
run_label="${NOMUX_VALIDATION_LABEL:-manual validation}"
allow_custom_label="${NOMUX_VALIDATION_ALLOW_CUSTOM_LABEL:-0}"
append_log=0
self_test=0

usage() {
  cat <<'USAGE'
Usage: scripts/manual/validation_report.sh [options]

Generate a dogfood validation report skeleton for one required matrix row.

Options:
  --label <name>        Required-row label to generate. See --list-labels.
  --nomux-bin <path>   NoMux binary to exercise. Default: NOMUX_BIN or target/debug/nomux.
  --append-log         Append the generated report to docs/validation-log.md.
  --allow-custom-label Allow exploratory labels outside the required matrix.
  --list-labels        Print required dogfood matrix labels.
  --self-test          Run script self-tests.
  -h, --help           Show this help.
USAGE
}

known_validation_labels() {
  cat <<'LABELS'
Linux local terminal
macOS Terminal.app
iTerm2
VS Code integrated terminal
Basic xterm-compatible terminal
SSH to Linux host
Existing tmux session
Existing Zellij session
LABELS
}

is_known_validation_label() {
  local candidate="$1"
  while IFS= read -r label; do
    [[ "$candidate" == "$label" ]] && return 0
  done < <(known_validation_labels)
  return 1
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
      --append-log)
        append_log=1
        shift
        ;;
      --allow-custom-label)
        allow_custom_label=1
        shift
        ;;
      --list-labels)
        known_validation_labels
        exit 0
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

parse_args "$@"

slugify() {
  printf '%s' "$1" \
    | tr '[:upper:]' '[:lower:]' \
    | sed -E 's/[^a-z0-9]+/-/g; s/^-+//; s/-+$//'
}

matrix_cell_text() {
  printf '%s' "$1" \
    | tr '\r\n' '  ' \
    | sed -E 's/[[:space:]]+/ /g; s/ *\| */ \/ /g; s/^ +//; s/ +$//'
}

matrix_result_cells() {
  case "$run_label" in
    "Linux local terminal" | "macOS Terminal.app" | "iTerm2" | "VS Code integrated terminal" | "Basic xterm-compatible terminal")
      printf 'TODO | TODO | N/A | TODO | TODO | TODO | TODO | TODO'
      ;;
    *)
      printf 'TODO | TODO | TODO | TODO | TODO | TODO | TODO | TODO'
      ;;
  esac
}

scope_note() {
  case "$run_label" in
    "Linux local terminal" | "macOS Terminal.app" | "iTerm2" | "VS Code integrated terminal" | "Basic xterm-compatible terminal")
      printf 'This local terminal row uses `N/A` for `SSH/nested reconnect`; record SSH, tmux, and nested Zellij behavior in their separate required rows.\n'
      ;;
    *)
      printf 'This row must record its own SSH/nested reconnect result unless a matching `Scoped:` decision is documented below.\n'
      ;;
  esac
}

append_report() {
  local report_text="$1"
  local validation_log="${NOMUX_VALIDATION_LOG:-docs/validation-log.md}"
  if [[ -s "$validation_log" ]]; then
    printf '\n%s\n' "$report_text" >> "$validation_log"
  else
    printf '%s\n' "$report_text" >> "$validation_log"
  fi
  printf 'Appended validation report to %s\n' "$validation_log" >&2
}

run_self_test() {
  is_known_validation_label "Linux local terminal"
  is_known_validation_label "iTerm2"
  ! is_known_validation_label "Mac terminal"
  [[ "$(slugify "2026-06-02 Linux local terminal")" == "2026-06-02-linux-local-terminal" ]]
  [[ "$(slugify "2026-06-02 SSH / tmux + Zellij")" == "2026-06-02-ssh-tmux-zellij" ]]
  [[ "$(matrix_cell_text ' Linux | `tmux` ')" == 'Linux / `tmux`' ]]

  run_label="Linux local terminal"
  [[ "$(matrix_result_cells)" == "TODO | TODO | N/A | TODO | TODO | TODO | TODO | TODO" ]]
  run_label="iTerm2"
  [[ "$(matrix_result_cells)" == "TODO | TODO | N/A | TODO | TODO | TODO | TODO | TODO" ]]
  run_label="SSH to Linux host"
  [[ "$(matrix_result_cells)" == "TODO | TODO | TODO | TODO | TODO | TODO | TODO | TODO" ]]
  [[ "$(scope_note)" == *"must record its own SSH/nested reconnect result"* ]]
  run_label="Linux local terminal"
  [[ "$(scope_note)" == *"separate required rows"* ]]

  local tmp_log
  tmp_log="$(mktemp)"
  NOMUX_VALIDATION_LOG="$tmp_log" append_report "self-test body" 2>/dev/null
  [[ "$(cat "$tmp_log")" == "self-test body" ]]
  rm -f "$tmp_log"

  printf 'validation_report self-test ok\n'
}

if [[ "$self_test" == "1" ]]; then
  run_self_test
  exit 0
fi

if ! is_known_validation_label "$run_label" && [[ "$allow_custom_label" != "1" ]]; then
  {
    echo "ERROR: unknown validation label: $run_label"
    echo "Use one of:"
    known_validation_labels | sed 's/^/  - /'
    echo "For exploratory non-matrix evidence, pass --allow-custom-label or set NOMUX_VALIDATION_ALLOW_CUSTOM_LABEL=1."
  } >&2
  exit 2
fi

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

generate_report() {
local run_timestamp
local report_heading
local report_anchor
local matrix_environment_cell
run_timestamp="$(date '+%Y-%m-%d %H%M%S %Z')"
report_heading="${run_timestamp} ${run_label}"
report_anchor="$(slugify "$report_heading")"
matrix_environment_cell="$(matrix_cell_text "$run_label")"

cat <<REPORT
## ${report_heading}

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
- Validation-log anchor: \`docs/validation-log.md#${report_anchor}\`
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

cat <<REPORT
Row Scope:

$(scope_note)

REPORT

cat <<'REPORT'
Manual Checklist:

Check each item with `[x]`, replace it with a result note, or record why it is
scoped out before changing the matrix row to `Pass` or `Scoped:`. The release
gate blocks evidence sections that still contain unchecked `- [ ]` items.

- [ ] Target row scope is clear: local terminal / SSH / tmux / nested Zellij / pane programs / small terminal.
- [ ] Unguided tester can find create/reconnect, help, new pane, split right/down, safe close, and detach without reading the validation checklist.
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
- [ ] Visible controls are readable without unexplained abbreviations.
- [ ] Alt+Arrow focus moves between panes, or the terminal-specific failure is recorded with CLI fallback.
- [ ] F1 help opens without losing the workspace.
- [ ] F9 layout menu is readable and does not imply clickable/key-capturing behavior.
- [ ] Mouse click-to-focus behavior is recorded with `mouse = "enabled"`.
- [ ] Mouse border-drag resize behavior is recorded with `mouse = "enabled"`.
- [ ] Mouse wheel behavior is recorded in shell output and a scroll-aware program.
- [ ] Mouse focus: works / does not work / not tested.
- [ ] Mouse border resize: works / does not work / not tested.
- [ ] Mouse wheel: terminal scrollback / pane app / inconsistent / not tested.
- [ ] F12 mouse toggle behavior is recorded for the current client.
- [ ] F12 toggle: works / intercepted / not tested.
- [ ] Shift-selection copy works when mouse is enabled, or the terminal-specific exception is recorded.
- [ ] Shift-copy: works / terminal-specific exception / not tested.
- [ ] `mouse = "disabled"` leaves terminal selection usable.
- [ ] Durable fallback: mouse = "disabled" confirmed / not tested.
- [ ] `nomux action bar --workspace-name dev --pane-count 3 --mouse on --width 120` shows explicit mouse context.
- [ ] `nomux action bar --mouse maybe` rejects invalid mouse context with an `on` or `off` hint.
- [ ] `NO_COLOR=1 nomux action bar --width 80` remains understandable.
- [ ] `nomux action bar --width 40 --ascii` still shows help/leave.
- [ ] `nomux help actions` gives a CLI fallback for each visible key.
- [ ] `nomux command history` gives a recovery clue after closing a NoMux-launched command pane.
- [ ] Post-leave reconnect with `nomux` is understandable.
- [ ] `nvim` keys are not stolen.
- [ ] `less` keys are not stolen.
- [ ] `htop` keys are not stolen.
- [ ] REPL keys are not stolen.
- [ ] AI CLI keys are not stolen, if tested.
- [ ] Saved command pane opens from an attached workspace.
- [ ] Pane preset opens from an attached workspace.
- [ ] Destructive operations explain confirmation and consequences.
- [ ] App-shell plugin menu opens with keyboard (`Alt+M`) and mouse click when the plugin artifact is installed.
- [ ] App-shell Session menu can list/switch running or exited sessions, or the failure is recorded with fallback commands.
- [ ] App-shell Commands menu can show configured commands/saved prompts, or unvalidated actions are clearly hints/fallbacks.
- [ ] Static fallback strip is used when the plugin artifact is absent and does not look clickable.
- [ ] One-command install or local source install was verified in this environment.
- [ ] Installed `nomux --version`, `nomux doctor`, and plugin artifact path were recorded.

Mouse Capability Evidence:

- Mouse focus: works / does not work / not tested
- Mouse border resize: works / does not work / not tested
- Mouse wheel: terminal scrollback / pane app / inconsistent / not tested
- Shift-copy: works / terminal-specific exception / not tested
- F12 toggle: works / intercepted / not tested
- Durable fallback: mouse = "disabled" confirmed / not tested

Matrix Cell Evidence:

Fill this table before changing the matching dogfood matrix row. A `Pass` cell
must have a non-placeholder evidence summary here; leave `TODO` or another
blocking result when evidence is incomplete.

| Matrix cell | Result | Evidence summary |
| --- | --- | --- |
| Core create/reconnect | TODO | TODO created, detached, listed, reattached, and cleaned up workspace |
| F-key actions | TODO | TODO physical bytes and matching NoMux/Zellij behavior recorded below |
| SSH/nested reconnect | TODO | TODO SSH or nested reconnect result; local terminal rows may use N/A with reason |
| Full-screen programs | TODO | TODO pane-program keys tested without NoMux stealing normal input |
| Small terminal | TODO | TODO narrow terminal display remained legible and detach/reconnect stayed visible |
| Copy/scrollback | TODO | TODO terminal copy and scrollback fallback were usable |
| App-shell plugin | TODO | TODO plugin menu opens with keyboard and mouse or fallback is explicitly validated |
| Install behavior | TODO | TODO one-command install or local source install was verified |

Physical Key Sequence Evidence:

Run `scripts/manual/function_key_probe.py` in the target terminal and paste the
captured bytes below. A `Pass` in the `F-key actions` matrix cell requires all
eight rows to contain non-placeholder physical bytes and matching observed
NoMux/Zellij behavior.

| Key | Physical bytes | Observed behavior |
| --- | --- | --- |
| F2 | TODO | TODO opens a new shell pane |
| F3 | TODO | TODO splits right |
| F4 | TODO | TODO splits down |
| F5 | TODO | TODO rename flow is understandable |
| F6 | TODO | TODO close behavior is clear and does not confuse close with detach |
| F7 | TODO | TODO focuses the next pane |
| F8 | TODO | TODO toggles zoom |
| F10 | TODO | TODO detaches without killing the workspace |

- Capture location: TODO outside NoMux / inside NoMux pane / SSH / tmux / nested Zellij
- Terminal app/version: TODO
- Transport path: TODO local / SSH / tmux / Zellij / nested
- `stty -a`: TODO
- Terminfo: TODO paste `infocmp "$TERM"` or `tput kf2 kf3 kf4 kf5 kf6 kf7 kf8 kf10 | od -An -tx1 -c`
- Note: byte evidence alone is not a pass; record matching NoMux/Zellij behavior too.

Observed Confusion:

- TODO include unguided discoverability hesitations, missed operations, and any confusion between close, kill, and detach.

Failures:

- TODO include command, observed output, expected output, terminal, and whether it blocks MVP.

Cleanup Evidence:

```text
TODO paste final `nomux sessions` output and cleanup commands.
```

Decision:

- TODO pass validation / fix before release / explicitly narrow MVP scope. If any dogfood matrix cell is `Scoped: <decision>`, include the same `Scoped:` decision text here with reason and release impact.

REPORT

cat <<REPORT
Dogfood Matrix Update:

Replace the matching row in \`docs/dogfood-matrix.md\` after this report is
complete. Use \`Pass\`, \`N/A\`, or \`Scoped: <decision>\` for releaseable cells;
leave \`Fail\`, \`Blocked\`, \`Partial\`, \`Evidence only\`, \`TODO\`, or
\`Not run\` only when the release gate should keep blocking.

\`\`\`markdown
| ${matrix_environment_cell} | $(matrix_result_cells) | [validation evidence](validation-log.md#${report_anchor}) |
\`\`\`

REPORT
}

report_text="$(generate_report)"
if [[ "$append_log" == "1" ]]; then
  append_report "$report_text"
else
  printf '%s\n' "$report_text"
fi
