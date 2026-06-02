# SSH And Terminal Validation

Use this checklist for validation matrix items that require a real terminal,
remote host, or interactive pane program. Fill in pass/fail/blocked results,
exact output, and any confusion found. Do not count a row as `Pass` from a
non-interactive shell or from the bounded PTY smoke alone.

## Prerequisites

- Build NoMux on the target host:

```bash
cargo build
target/debug/nomux version
zellij --version
```

- Run the bounded local preflight if `python3` and `pexpect` are available.
  This catches obvious generated-config, detach, pane-program, nested-mux, and
  small-terminal regressions before slower human checks, but it is not a
  substitute for the real terminal matrix:

```bash
scripts/manual/preflight_validation.sh
```

- For targeted reruns, the preflight expands to:

```bash
scripts/manual/pty_fkey_smoke.py
scripts/manual/pty_program_smoke.py
scripts/manual/nested_mux_smoke.py
scripts/manual/pty_small_terminal_smoke.py
```

- If a remote Linux host is available, run the bounded SSH smoke as a preflight.
  The remote directory must already contain the same NoMux commit and a built
  `target/debug/nomux`; the helper does not copy files or build on the remote
  host. This checks remote `doctor` SSH diagnostics plus detached
  create/list/cleanup across separate SSH commands. It does not satisfy the
  required `SSH to Linux host` row, physical F-key bytes, disconnect/reconnect
  ergonomics, copy/scrollback, or human discoverability:

```bash
scripts/manual/ssh_smoke.py --host user@example.com --remote-dir /path/to/nomux
```

- Capture preflight evidence for the generated report. Prefer running this
  inside a terminal transcript such as `script` when available:

```bash
script -q "nomux-validation-$(date +%Y%m%d-%H%M%S).log"
date -Is
git rev-parse HEAD
uname -a
printf 'TERM=%s COLORTERM=%s SHELL=%s TMUX=%s ZELLIJ=%s SSH_TTY=%s\n' \
  "${TERM-}" "${COLORTERM-}" "${SHELL-}" "${TMUX-}" "${ZELLIJ-}" "${SSH_TTY-}"
tput cols lines
target/debug/nomux version
zellij --version
stty -a
infocmp "$TERM" > "nomux-validation-terminfo-${TERM:-unknown}.txt" || true
tput kf2 kf3 kf4 kf5 kf6 kf7 kf8 kf10 | od -An -tx1 -c || true
scripts/manual/function_key_probe.py
```

- Use an isolated state directory:

```bash
export NOMUX_HOME="$(mktemp -d)"
```

- Start from no NoMux metadata:

```bash
target/debug/nomux
target/debug/nomux doctor
```

- Generate one evidence template for the target environment after `NOMUX_HOME`
  and terminal context are set, then append it to the validation log. Use
  `scripts/manual/validation_report.sh --list-labels` for the exact required
  environment labels:

```bash
scripts/manual/validation_report.sh --label "<environment name>" --append-log
```

For a guided wrapper that prints this order and the final apply/gate commands,
run:

```bash
scripts/manual/interactive_validation.sh --label "<environment name>"
```

## Local Interactive Terminal

This section covers local terminal rows such as `Linux local terminal`,
`macOS Terminal.app`, `iTerm2`, `VS Code integrated terminal`, and
`Basic xterm-compatible terminal`. Leave the `SSH/nested reconnect` matrix cell
as `N/A` for these rows; SSH, tmux, and nested Zellij have separate rows.

1. Run an unguided discoverability pass with a tester who has not memorized the
   key list. Tell them only: "Run `target/debug/nomux`, create or reconnect to a
   workspace, then find how to open a new pane, split right/down, close a pane,
   detach without killing the workspace, and get help." Record whether they
   found each operation from the CLI/lobby/action bar without reading this
   checklist, and record every hesitation or wrong destructive interpretation.
2. Create a workspace:

```bash
target/debug/nomux new --layout dev local-dev
```

3. Confirm the NoMux action pane/bar is visible.
4. Type normal shell text, including `f2`, `f3`, `?`, and printable punctuation,
   and confirm it is sent to the shell instead of captured by NoMux.
5. Press `F2`; record the physical bytes and confirm a new shell pane opens.
6. Press `F3`; record the physical bytes and confirm the active pane splits right.
7. Press `F4`; record the physical bytes and confirm the active pane splits down.
8. Press `F5`; record the physical bytes and confirm pane rename flow is understandable.
9. Press `F7`; record the physical bytes and confirm focus moves to the next pane.
10. Press `F8`; record the physical bytes and confirm zoom toggles.
11. Press `F6` on an idle pane; record the physical bytes, whether Zellij asks for confirmation, and
    whether the behavior is clear. Afterward, confirm only the intended pane
    closed, the workspace still exists, and `target/debug/nomux sessions` shows
    the expected running workspace.
12. Press `F10`; record the physical bytes and confirm the client detaches and the workspace remains running.
    Then run `target/debug/nomux sessions`, confirm the workspace is still
    listed as running, and reattach successfully.
13. Run `target/debug/nomux`; confirm it reconnects or shows the running
    workspace clearly.

## SSH Session

1. SSH to a Linux host with Zellij installed.
2. Build or copy the same NoMux commit.
3. Repeat the local interactive terminal checklist over SSH.
4. Close the SSH connection without killing the workspace.
5. Reconnect over SSH and run:

```bash
target/debug/nomux
target/debug/nomux sessions
```

6. Confirm the previous workspace is discoverable and attachable.

## Nested Multiplexer

Run the local interactive checklist inside:

- an existing `tmux` session,
- an existing Zellij session.

Record whether `nomux doctor` warns clearly and whether NoMux controls remain
usable or degrade understandably.

## Pane Programs

Inside a NoMux workspace, run each program in a pane and verify normal program
keys are not stolen by NoMux controls:

- shell,
- `nvim`,
- `less`,
- `htop`,
- Python or Node REPL,
- AI CLI if available,
- nested SSH.

For each program, verify that help, split/new pane, focus, zoom, detach, and
safe close behavior are still discoverable.

## Small Terminal And Fallbacks

Run:

```bash
target/debug/nomux help terminal
COLUMNS=40 target/debug/nomux action bar --width 40
target/debug/nomux action bar --width 40 --ascii
NO_COLOR=1 target/debug/nomux doctor
TERM=dumb target/debug/nomux doctor
```

Then resize the real terminal to a narrow width and confirm the action display
remains legible and does not hide the detach/reconnect path.
Confirm `nomux help terminal` names `unicode = "ascii"`, `mouse = "disabled"`,
`nomux command history`, saved-command rerun recovery, the configured mouse
mode in `nomux doctor`, the `F12` mouse toggle, and the fact that NoMux cannot
detect live per-client mouse capture from a detached CLI command.
Confirm the visible controls in `nomux help actions` have CLI fallbacks for
new pane, split, focus, zoom, layouts, leave/reconnect, and close-pane.
Confirm mouse focus, border resize, wheel behavior, Shift-copy, F12 toggle, and
the durable `mouse = "disabled"` fallback are each recorded as working,
unavailable, or not tested for this terminal.
Confirm terminal-emulator copy and scrollback still work from a shell pane and
while a full-screen pane program such as `less` or `nvim` is focused.

## Cleanup

Before ending the validation run:

```bash
target/debug/nomux sessions
target/debug/nomux kill <workspace> --yes
rm -rf "$NOMUX_HOME"
```

Finish the generated report in `docs/validation-log.md` by replacing every
`TODO` with the observed pass/fail/blocked result, reproduction commands, and
whether any failure blocks MVP usability or narrows scope. Then update the
matching row in `docs/dogfood-matrix.md` from the completed Matrix Cell
Evidence table:

```bash
scripts/manual/apply_validation_result.py \
  --label "<environment name>" \
  --anchor "<validation-log-anchor>"
```

Run `scripts/manual/release_gate.sh` after applying the result.
