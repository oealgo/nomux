# Dogfood Matrix

Use this matrix before calling an MVP release usable. Record terminal, OS,
Zellij version, command output, and any confusion found.

Run `scripts/manual/preflight_validation.sh` first for repeatable local
preflight coverage. It runs `scripts/manual/phase0_validation.sh`,
`scripts/manual/pty_fkey_smoke.py`, `scripts/manual/pty_program_smoke.py`,
`scripts/manual/nested_mux_smoke.py`,
`scripts/manual/pty_small_terminal_smoke.py`, and report/gate self-tests in a
fixed order. If a remote Linux host is available, add
`--ssh-host <host> --ssh-remote-dir <repo>` to include the bounded SSH preflight
for `doctor`, detached create/list, and cleanup behavior. These scripts
serialize through a shared temporary lock because they create real `nomux-*`
Zellij backend sessions. For each real terminal, SSH, nested multiplexer,
physical F-key, or full-screen pane-program run, set up the target environment
and then generate one prefilled evidence report before testing. Use
`scripts/manual/validation_report.sh --list-labels` to see the exact labels that
match required matrix rows:

```bash
scripts/manual/validation_report.sh --label "<environment name>" --append-log
```

Or run the wrapper below from the real target terminal to append the same
template and print the follow-up commands in order:

```bash
scripts/manual/interactive_validation.sh --label "<environment name>"
```

Then use `scripts/manual/ssh_validation.md` for the interactive checklist and
replace every generated `TODO` in `docs/validation-log.md` with pass/fail,
exact output, confusion found, and release impact. The generated report includes
the validation-log anchor and a dogfood matrix row skeleton. After the evidence
section is complete, use:

```bash
scripts/manual/apply_validation_result.py \
  --label "<environment name>" \
  --anchor "<validation-log-anchor>"
```

The helper updates the matching required row from the completed `Matrix Cell
Evidence` table and refuses sections that still contain `TODO` or unchecked
checklist items.

Use `scripts/manual/release_gate.sh` before any release-ready claim. It exits
non-zero while any required matrix row is missing, lacks a validation-log
evidence link, points at a missing validation-log section, links to a section
that still contains `TODO`, lacks an `Overall: Pass` result for unscoped rows,
contains a required `Pass` cell without matching `Matrix Cell Evidence`, or
contains unchecked generated checklist items. It also fails on any matrix cell
other than `Pass`, `N/A`, or `Scoped: <decision>`. Only use `Scoped:` after
recording a matching `Scoped:` decision and release impact in
`docs/validation-log.md`. Run `scripts/manual/release_gate.sh --self-test`
after editing the gate.

For `F-key actions`, a row is not `Pass` unless the validation log records both
the physical key bytes for F2/F3/F4/F5/F6/F7/F8/F10 and the matching observed
NoMux/Zellij behavior. Byte evidence without behavior is `Partial` or
`Evidence only`, not a pass. The release gate enforces the generated
`Key / Physical bytes / Observed behavior` evidence table for any required row
whose `F-key actions` cell is `Pass`.

## Coverage Matrix

Do not call the MVP release-ready until every required cell is either `Pass` or
has an explicit scope decision recorded in `docs/validation-log.md`.

| Environment | Core create/reconnect | F-key actions | SSH/nested reconnect | Full-screen programs | Small terminal | Copy/scrollback | App-shell plugin | Install behavior | Evidence link |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Codex Linux PTY smoke | Partial pass: create, detach, attachability | Partial pass: SS3 F2; CSI F3/F4/F6 idle close/F7/F8/F10; SS3 F3 caveat | Partial pass: bounded tmux lifecycle and Zellij env diagnostic smoke | Partial pass: bounded `vim`, `less`, `htop`, Python REPL, and Node REPL smoke | Partial pass: bounded 40x12 PTY smoke | N/A: bounded smoke only | N/A: bounded smoke only | Partial pass: dry-run/source checks only | [2026-06-02 Linux PTY F-Key Action Smoke](validation-log.md#2026-06-02-linux-pty-f-key-action-smoke), [2026-06-02 Linux PTY Pane Program Smoke](validation-log.md#2026-06-02-linux-pty-pane-program-smoke), [2026-06-02 Linux Nested Mux Smoke](validation-log.md#2026-06-02-linux-nested-mux-smoke), [2026-06-02 Linux PTY Small Terminal Smoke](validation-log.md#2026-06-02-linux-pty-small-terminal-smoke) |
| Bounded SSH smoke | Partial pass: helper self-test/dry-run only; live SSH not run | N/A: bounded smoke only | Partial pass: helper self-test/dry-run only; live SSH not run | N/A: bounded smoke only | N/A: bounded smoke only | N/A: bounded smoke only | N/A: bounded smoke only | N/A: bounded smoke only | [2026-06-02 Bounded SSH Smoke Helper](validation-log.md#2026-06-02-bounded-ssh-smoke-helper) |
| Linux local terminal | Not run | Not run | N/A | Not run | Not run | Not run | Not run | Not run | TODO |
| macOS Terminal.app | Not run | Not run | N/A | Not run | Not run | Not run | Not run | Not run | TODO |
| iTerm2 | Not run | Not run | N/A | Not run | Not run | Not run | Not run | Not run | TODO |
| VS Code integrated terminal | Not run | Not run | N/A | Not run | Not run | Not run | Not run | Not run | TODO |
| Basic xterm-compatible terminal | Not run | Not run | N/A | Not run | Not run | Not run | Not run | Not run | TODO |
| SSH to Linux host | Not run | Not run | Not run | Not run | Not run | Not run | Not run | Not run | TODO |
| Existing tmux session | Not run | Not run | Not run | Not run | Not run | Not run | Not run | Not run | TODO |
| Existing Zellij session | Not run | Not run | Not run | Not run | Not run | Not run | Not run | Not run | TODO |

## Thin-Layer Validation

Use these rows to confirm NoMux behaves as a convenience layer around native
Zellij instead of hiding or replacing it.

| Thin-layer behavior | Linux terminal | SSH | Nested mux | Small terminal | Evidence |
| --- | --- | --- | --- | --- | --- |
| Native Zellij tab/status bars visible | Partial pass: bounded layout probe | Not run | Not run | Not run | [2026-06-05 Thin Zellij Layer Verification](validation-log.md#2026-06-05-thin-zellij-layer-verification) |
| NoMux menu keyboard path | Partial pass: plugin unit tests | Not run | Not run | Not run | [2026-06-05 Thin Zellij Layer Verification](validation-log.md#2026-06-05-thin-zellij-layer-verification) |
| NoMux menu mouse path | Not run | Not run | Not run | Not run | [2026-06-05 Thin Zellij Layer Verification](validation-log.md#2026-06-05-thin-zellij-layer-verification) |
| Native Zellij session manager launcher | Partial pass: plugin unit tests | Not run | Not run | Not run | [2026-06-05 Thin Zellij Layer Verification](validation-log.md#2026-06-05-thin-zellij-layer-verification) |
| Native Zellij layout manager launcher | Partial pass: plugin unit tests | Not run | Not run | Not run | [2026-06-05 Thin Zellij Layer Verification](validation-log.md#2026-06-05-thin-zellij-layer-verification) |
| Workspace compatibility alias | Pass: CLI tests | Not run | Not run | Not run | [2026-06-05 Thin Zellij Layer Verification](validation-log.md#2026-06-05-thin-zellij-layer-verification) |
| Missing Zellij guidance | Pass: CLI/install tests | Not run | Not run | Not run | [2026-06-05 Thin Zellij Layer Verification](validation-log.md#2026-06-05-thin-zellij-layer-verification) |
| No nested session inside Zellij | Pass: CLI tests | Not run | Not run | Not run | [2026-06-05 Thin Zellij Layer Verification](validation-log.md#2026-06-05-thin-zellij-layer-verification) |

## Core Flow

- Fresh install with no metadata: `nomux`
- Missing backend binary: `PATH="" nomux sessions`
- Backend diagnostics: `nomux doctor`
- Confirm `nomux doctor` reports stale metadata count and cleanup hint when
  metadata exists for a missing backend session.
- Create workspace: `nomux new demo`
- Reconnect: close terminal, run `nomux`
- List workspaces: `nomux sessions`
- Confirm `nomux sessions` shows known pane count and labels/commands when
  metadata has them.
- Confirm a Zellij session listed as `(EXITED - attach to resurrect)` appears
  as `exited`, not `running`.
- Duplicate name: `nomux new demo`
- Kill confirmation: `nomux kill demo`
- Kill confirmed: `nomux kill demo --yes`

## Detached Monitor

- Start detached: `nomux start monitor --detach`
- Confirm reconnect copy is printed.
- Confirm `nomux sessions` shows `monitor`.
- Reconnect: `nomux attach monitor`
- Kill externally with Zellij, then confirm NoMux reports stale metadata.
- Clean stale metadata: `nomux cleanup monitor --yes`

## In-Session Actions

- Confirm simple layout shows action help.
- `nomux help`
- `nomux help actions`
- `nomux help commands`
- `nomux help layouts`
- `nomux help config`
- Confirm action bar shows F-key actions.
- `F2` opens a new shell pane.
- `F3` splits right.
- `F4` splits down.
- `F5` enters rename pane flow.
- `F6` closes the focused pane only after expected backend confirmation/behavior is understood.
- `F7` focuses the next pane.
- `F8` zooms/unzooms the focused pane.
- `F10` detaches from the workspace.
- `nomux action help`
- `nomux action new-shell`
- `nomux action split-right`
- `nomux action split-down`
- `nomux action resize increase right`
- `nomux action resize decrease left`
- `nomux action zoom`
- `nomux action focus-next`
- `nomux action focus-previous`
- `nomux action focus left`
- `nomux action rename renamed`
- `nomux action close-pane` refuses without `--yes`.
- `nomux action close-pane --yes`

## Saved Commands

- `nomux command list` with no saved commands.
- `nomux command pick`
- `nomux command pick --query test`
- `nomux command pick --query zzz` clearly says no commands matched.
- `nomux command add tests -- cargo test`
- `nomux command add server --long-running -- npm run dev`
- `nomux command add say -- printf 'hello world'`
- `nomux command list` shows saved commands and long-running labels.
- `nomux command run tests --workspace <running-workspace>` opens a new pane.
- `nomux command pick --run tests --workspace <running-workspace>` opens a new pane.
- Confirm the command text is shown before execution.
- Confirm the picker remains generic and does not promote any AI/tool brand.
- Confirm fuzzy filtering ranks compact matches first.
- Confirm quoted arguments are preserved without `sh -lc`.
- `nomux command run missing --workspace <running-workspace>` fails before backend action.
- `nomux command remove tests`

## Palette And Pane Presets

- Add a shell pane preset named `scratch`.
- Add a command pane preset named `logs`.
- `nomux preset list`
- `nomux preset run scratch --workspace <running-workspace>` opens a shell pane.
- `nomux preset run logs --workspace <running-workspace>` opens the command pane.
- `nomux palette --query split` shows split actions.
- `nomux palette --query logs` shows the pane preset.
- `nomux palette --query <running-workspace>` shows an attach row.
- `nomux palette --run logs --workspace <running-workspace>` opens the preset.
- Confirm palette rows show exact commands that can be copied or rerun.

## Built-In Layouts

- `nomux layout list`
- `nomux layout preview dev`
- `nomux new --layout simple --detach simple-check`
- `nomux new --layout default --detach default-check`
- `nomux new --layout dev --detach dev-check`
- `nomux start monitor --detach`
- `nomux new --layout grid --detach grid-check`
- Confirm each layout shows the NoMux action bar/help pane.
- Confirm `dev` and `default` make server/tests panes easy to find.

## Terminal Environments

- Linux local terminal.
- macOS Terminal.app.
- iTerm2.
- VS Code integrated terminal.
- Basic `xterm`-compatible terminal.
- SSH session.
- Existing tmux session.
- Existing Zellij session.

## Pane Programs

- Shell.
- `nvim`.
- `less`.
- `htop`.
- Python or Node REPL.
- AI CLI if available.
- Nested SSH.

## Accessibility And Fallbacks

- `nomux help terminal`
- `NO_COLOR=1 nomux doctor`
- Config `unicode = "ascii"`
- Config `mouse = "disabled"`
- Small terminal width.
- `TERM=dumb nomux doctor`
- Confirm every visible key in `nomux help actions` has a CLI fallback.
- Confirm `nomux command history` and saved-command rerun guidance are visible.
- Confirm post-leave reconnect is understandable from `nomux` and `nomux sessions`.
- Confirm terminal-emulator copy and scrollback still work in shell and
  full-screen pane programs.
- Config parse error names the exact config path.

## Destructive Copy Review

- `nomux kill <workspace>` names the workspace, shows project path if known,
  warns that running commands will terminate, and prints the exact `--yes`
  command.
- `nomux cleanup <workspace>` names the workspace, shows project path if known,
  says it only removes stale metadata, and prints the exact `--yes` command.
- `nomux action close-pane` warns that the focused pane command may terminate
  and prints the exact `--yes` command.
- Running workspace cleanup refuses and points to `nomux kill`.

## Known Manual Re-Test Items

`F10` detach is provided through NoMux-generated Zellij config and must be
manually validated in real terminals after release packaging or Zellij upgrades.
`nomux doctor` should report native detach availability on current Zellij
versions; if it does not, the visible menu/status copy must fall back to the
exact supported keyboard path.

Mouse click delivery, focus return after floating managers, terminal-emulator
copy behavior, and native mouse resize remain attached-terminal checks. Unit and
bounded layout probes cover command dispatch and placement, but they cannot
prove those terminal-client interactions.
