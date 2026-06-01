# SSH And Terminal Validation

Use this checklist for the validation matrix items that require a real terminal,
remote host, or interactive pane program. Start each run by generating a
prefilled report, then fill in pass/fail/blocked results, exact output, and any
confusion found:

```bash
NOMUX_VALIDATION_LABEL="Linux local terminal" \
  scripts/manual/validation_report.sh >> docs/validation-log.md
```

## Prerequisites

- Build NoMux on the target host:

```bash
cargo build
target/debug/nomux version
zellij --version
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

- Generate an evidence template for the target environment and append it to the
  validation log:

```bash
NOMUX_VALIDATION_LABEL="<environment name>" \
  scripts/manual/validation_report.sh >> docs/validation-log.md
```

## Local Interactive Terminal

1. Create a workspace:

```bash
target/debug/nomux new --layout dev local-dev
```

2. Confirm the NoMux action pane/bar is visible.
3. Type normal shell text, including `f2`, `f3`, `?`, and printable punctuation,
   and confirm it is sent to the shell instead of captured by NoMux.
4. Press `F2`; confirm a new shell pane opens.
5. Press `F3`; confirm the active pane splits right.
6. Press `F4`; confirm the active pane splits down.
7. Press `F5`; confirm pane rename flow is understandable.
8. Press `F7`; confirm focus moves to the next pane.
9. Press `F8`; confirm zoom toggles.
10. Press `F6` on an idle pane; record whether Zellij asks for confirmation and
    whether the behavior is clear. Afterward, confirm only the intended pane
    closed, the workspace still exists, and `target/debug/nomux sessions` shows
    the expected running workspace.
11. Press `F10`; confirm the client detaches and the workspace remains running.
    Then run `target/debug/nomux sessions`, confirm the workspace is still
    listed as running, and reattach successfully.
12. Run `target/debug/nomux`; confirm it reconnects or shows the running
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
whether any failure blocks MVP usability or narrows scope.
