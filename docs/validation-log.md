# Validation Log

## Manual Validation Run Template

Use `scripts/manual/validation_report.sh` to generate this structure with
environment evidence filled in. Do not mark a manual validation item complete
until the run has been performed in the named environment and the result is
recorded as `Pass`, `Fail`, or `Blocked`.

- Result: Not run / Pass / Fail / Blocked
- Environment: OS, terminal, shell, dimensions, SSH/tmux/Zellij state
- Versions: NoMux commit, NoMux version, Zellij version
- Transcript: path or pasted command output
- Reproduction commands: exact commands and keys used
- Physical key bytes: output from `scripts/manual/function_key_probe.py`,
  plus where it was captured: outside NoMux, inside NoMux, SSH, tmux, or nested
  Zellij
- Confusion observed: user-visible ambiguity or surprise
- Release impact: none / blocks MVP / narrows supported scope
- Follow-up: issue, commit, or explicit no-action decision

## 2026-06-02 Default-Width Action Bar Discoverability

Result:

- Overall: Pass for automated renderer/CLI coverage.
- Release impact: improves discoverability for real terminal validation by
  keeping every advertised default F-key operation visible at 80 columns.

Environment:

- OS environment: Linux non-interactive test run
- NoMux commit before change: `fd830b9`
- NoMux version: `0.1.0`

Commands:

```bash
cargo test --test cli_smoke action_bar_renders_discoverable_actions
target/debug/nomux action bar --width 80
target/debug/nomux action bar --width 80 --ascii
```

Observed:

- The pre-change 80-column bar rendered `F2`, `F3`, `F7`, `F8`, `F6`,
  `F10`, and `Help`, but omitted `F4` split down and `F5` rename.
- The renderer now uses a compact `NoMux:` header for the priority fallback,
  allowing the 80-column Unicode and ASCII bars to show:
  `F2 New`, `F3 R`, `F4 D`, `F5 Ren`, `F7 Next`, `F8 Zoom`, `F6 Close`, and
  `F10 Detach`.
- Built-in layout fallback strings now use the same compact 80-column action
  bar when `nomux action bar` is unavailable inside the pane.
- Small-width bars still fall back to compact `Actions`/`Help` output.
- This does not replace real terminal validation of physical F-key behavior.

## 2026-06-02 Release Gate Script

Result:

- Overall: Pass for expected blocked behavior against the current incomplete
  dogfood matrix.
- Release impact: prevents accidental release-ready claims while required
  validation rows still contain `TODO` or `Not run`.

Command:

```bash
scripts/manual/validation_report.sh --self-test
scripts/manual/validation_report.sh --list-labels
scripts/manual/release_gate.sh --self-test
scripts/manual/release_gate.sh
```

Observed:

- The validation report self-test passed, covering GitHub-compatible anchor
  generation, matrix row cell normalization, and local versus SSH matrix
  skeleton defaults.
- The validation report label list prints the exact required dogfood matrix
  environment labels and rejects unknown labels unless explicitly overridden for
  exploratory evidence.
- The gate self-test passed, covering a fully releasable matrix, missing
  required rows, incomplete evidence links, missing validation-log anchors,
  linked evidence sections with remaining `TODO`s, missing `Overall: Pass`,
  missing `Scoped:` decisions, and `Partial pass` / `Evidence only` cells.
- The gate exited `1` and listed the still-unvalidated real environment rows:
  Linux local terminal, macOS Terminal.app, iTerm2, VS Code integrated
  terminal, basic xterm-compatible terminal, SSH to Linux host, existing tmux
  session, and existing Zellij session.
- The supplemental Codex PTY smoke row is marked `N/A` for out-of-scope cells
  so it does not block the release gate by itself.

## 2026-06-02 Bounded SSH Smoke Helper

Result:

- Overall: Partial pass for helper self-test and dry-run coverage only; live
  SSH host execution was not run in this environment.
- Release impact: improves repeatability of SSH preflight checks, but does not
  close the required `SSH to Linux host` validation row.

Environment:

- OS environment: Linux non-interactive test run
- NoMux commit before helper change: `b2c2d49`
- Helper: `scripts/manual/ssh_smoke.py`
- Report generator: `scripts/manual/validation_report.sh`

Commands:

```bash
python3 -m py_compile scripts/manual/ssh_smoke.py
cargo test --test manual_validation_scripts ssh_smoke -- --nocapture
scripts/manual/ssh_smoke.py --self-test
scripts/manual/ssh_smoke.py --dry-run --host example.invalid --remote-dir /srv/nomux --workspace ssh-doc-smoke
scripts/manual/validation_report.sh --self-test
scripts/manual/validation_report.sh --label "Linux local terminal" --nomux-bin target/debug/nomux
scripts/manual/release_gate.sh --self-test
```

Observed:

- The helper documents that it is a bounded SSH environment smoke and does not
  replace human-attached SSH validation.
- Dry-run output prints the target host, remote repo directory, workspace name,
  and planned checks without opening an SSH connection.
- The live helper path is designed to use a remote temporary `NOMUX_HOME`,
  assert `nomux doctor` reports `ssh=true`, create a detached workspace, list it
  from a separate SSH command, and clean it up.
- `validation_report.sh` supports explicit `--label`, `--nomux-bin`,
  `--allow-custom-label`, and `--append-log` options so validators do not have
  to rely on environment variables and shell redirection for required row
  evidence.
- The release gate self-test now covers `Bounded SSH smoke` as a supplemental
  row and rejects attempts to promote that row to `Pass`.

Remaining validation:

- Run the helper against a real Linux SSH host that already has the same commit
  built.
- Run the human-attached `SSH to Linux host` checklist, including physical
  function-key bytes, disconnect/reconnect behavior, copy/scrollback,
  full-screen program behavior, nested mux behavior, and discoverability.

## 2026-06-02 Local Preflight Wrapper

Result:

- Overall: Pass for the bounded local preflight wrapper in this Codex Linux
  environment; this does not replace human-attached validation.
- Release impact: reduces the chance that validators skip or reorder required
  preflight checks before filling the dogfood matrix.

Environment:

- OS environment: Linux non-interactive test run
- Helper: `scripts/manual/preflight_validation.sh`

Commands:

```bash
cargo test --test manual_validation_scripts preflight_validation
scripts/manual/preflight_validation.sh --self-test
scripts/manual/preflight_validation.sh --dry-run --ssh-host example.invalid --ssh-remote-dir /srv/nomux
scripts/manual/preflight_validation.sh
```

Observed:

- The wrapper documents the bounded local validation sequence in one place:
  non-interactive validation, PTY F-key smoke, pane-program smoke, nested-mux
  smoke, small-terminal smoke, validation-report self-test, and release-gate
  self-test.
- `--dry-run` prints the command plan without creating sessions.
- `--ssh-host` and `--ssh-remote-dir` include the bounded SSH smoke in the same
  plan when a remote host is available.
- The full wrapper run passed `phase0_validation.sh`, `pty_fkey_smoke.py`,
  `pty_program_smoke.py`, `nested_mux_smoke.py`,
  `pty_small_terminal_smoke.py`, `validation_report.sh --self-test`, and
  `release_gate.sh --self-test`.

Remaining validation:

- Complete the required human-attached terminal, SSH, nested mux, full-screen
  program, small-terminal, and copy/scrollback matrix rows.

## 2026-06-02 F-Key Evidence Gate Hardening

Result:

- Overall: Pass for release-gate and report-generator self-tests.
- Release impact: prevents false release-ready claims where `F-key actions` is
  marked `Pass` without physical key byte evidence and observed behavior for
  every required F-key.

Environment:

- OS environment: Linux non-interactive test run
- Scope: validation tooling only; not human-attached F-key validation

Commands:

```bash
bash -n scripts/manual/validation_report.sh scripts/manual/release_gate.sh scripts/manual/preflight_validation.sh
scripts/manual/validation_report.sh --self-test
scripts/manual/release_gate.sh --self-test
cargo test --test manual_validation_scripts validation_report_label_generates_required_row_scope -- --nocapture
```

Observed:

- `validation_report.sh` now generates a structured `Key / Physical bytes /
  Observed behavior` table for F2/F3/F4/F5/F6/F7/F8/F10.
- `release_gate.sh --self-test` proves a required row with `F-key actions =
  Pass` fails when that table is absent or incomplete, even if the evidence
  section says `Overall: Pass`.
- The gate accepts a releasable `F-key actions` cell only when all required
  F-key rows have non-placeholder byte evidence and non-placeholder observed
  behavior.

Remaining validation:

- Capture the actual physical key bytes and behavior in each real target
  terminal row.

## 2026-06-02 Matrix Cell Evidence Gate Hardening

Result:

- Overall: Pass for release-gate and report-generator self-tests.
- Release impact: prevents false release-ready claims where individual dogfood
  matrix cells are marked `Pass` without row-specific evidence.

Environment:

- OS environment: Linux non-interactive test run
- Scope: validation tooling only; not human-attached validation

Commands:

```bash
scripts/manual/release_gate.sh --self-test
scripts/manual/validation_report.sh --self-test
cargo test --test manual_validation_scripts validation_report_label_generates_required_row_scope -- --nocapture
```

Observed:

- `validation_report.sh` now generates a `Matrix Cell Evidence` table covering
  core create/reconnect, F-key actions, SSH/nested reconnect, full-screen
  programs, small terminal, and copy/scrollback.
- `release_gate.sh --self-test` proves a required `Pass` cell fails without a
  matching completed `Matrix Cell Evidence` row, even when the evidence section
  has `Overall: Pass`.
- Scoped cells still require a matching `Scoped:` decision, while the other
  `Pass` cells in the same row continue to require matrix-cell evidence.

Remaining validation:

- Fill the matrix-cell evidence table with observed facts for every real
  target environment before changing any required matrix cell to `Pass`.

## 2026-06-02 Manual Checklist Gate Hardening

Result:

- Overall: Pass for release-gate and report-generator self-tests.
- Release impact: prevents false release-ready claims where a generated manual
  checklist is left unchecked in a linked evidence section.

Environment:

- OS environment: Linux non-interactive test run
- Scope: validation tooling only; not human-attached validation

Commands:

```bash
scripts/manual/release_gate.sh --self-test
scripts/manual/validation_report.sh --self-test
cargo test --test manual_validation_scripts validation_report_label_generates_required_row_scope -- --nocapture
```

Observed:

- `validation_report.sh` now states that checklist items must be checked,
  replaced with result notes, or explicitly scoped before a row can be marked
  releaseable.
- `release_gate.sh --self-test` proves a required evidence section with an
  unchecked `- [ ]` item is blocked, even if the section otherwise has
  `Overall: Pass`, matrix-cell evidence, and F-key evidence.

Remaining validation:

- During real dogfood runs, replace every generated checklist item with checked
  evidence or a scoped decision before marking the matching row releaseable.

## 2026-06-02 Matrix Update Helper

Result:

- Overall: Pass for helper self-test and focused integration tests.
- Release impact: reduces manual row-copying errors after a real dogfood
  evidence section is completed.

Environment:

- OS environment: Linux non-interactive test run
- Helper: `scripts/manual/apply_validation_result.py`
- Scope: validation tooling only; not human-attached validation

Commands:

```bash
python3 scripts/manual/apply_validation_result.py --self-test
cargo test --test manual_validation_scripts apply_validation_result -- --nocapture
```

Observed:

- The helper reads a completed validation-log section by anchor, extracts the
  generated `Matrix Cell Evidence` table, and builds the matching dogfood
  matrix row.
- It updates required human matrix rows only, and refuses unknown labels.
- It refuses evidence sections that still contain `TODO` or unchecked checklist
  items, so it cannot apply incomplete generated reports.
- `--dry-run` prints the replacement row without modifying
  `docs/dogfood-matrix.md`.

Remaining validation:

- Use the helper after each real terminal/SSH/nested dogfood run, then run
  `scripts/manual/release_gate.sh`.

## 2026-06-02 Linux PTY F-Key Action Smoke

Result:

- Overall: Pass for a bounded Codex PTY smoke; this does not replace real
  terminal, SSH, nested mux, macOS, full-screen program, copy, or scrollback
  validation.
- Release impact: reduces risk for generated F-key bindings, but does not
  close the manual validation backlog.

Environment:

- OS environment: Linux Codex PTY
- Backend: `zellij 0.43.1`
- NoMux commit: `afddf8c`
- NoMux version: `0.1.0`
- NoMux state: isolated `NOMUX_HOME=/tmp/tmp.fbgQMyRvat`

Commands and interaction:

```bash
NOMUX_HOME=/tmp/tmp.fbgQMyRvat target/debug/nomux new --layout simple f3-csi-pty
# dismissed Zellij first-run overlay with Esc
# sent F3 as ESC [13~
# sent F4 as ESC [14~
# sent F7 as ESC [18~
# sent F8 as ESC [19~
# sent F10 as ESC [21~
NOMUX_HOME=/tmp/tmp.fbgQMyRvat target/debug/nomux sessions
NOMUX_HOME=/tmp/tmp.fbgQMyRvat target/debug/nomux kill f3-csi-pty --yes
```

Observed:

- The attached Zellij client opened in the PTY and displayed the NoMux action
  bar with `F2`, `F3`, `F7`, `F8`, `F6`, and `F10`.
- `F3` split the focused pane right and produced an additional pane shown as
  `Pane #3`.
- `F4` split the focused pane down and produced an additional pane shown as
  `Pane #4`.
- `F7` moved focus; the highlighted pane frame changed.
- `F8` zoomed the focused action/help pane to full screen.
- `F10` detached cleanly and Zellij printed `Bye from Zellij!`.
- After detach, `nomux sessions` showed `f3-csi-pty` as `running`.
- Cleanup removed the NoMux workspace.

Additional PTY observation:

- In a prior attached PTY with `NOMUX_HOME=/tmp/tmp.x6zfZvQNCW`, `F2` sent as
  `ESC O Q` opened a new shell pane shown as `Pane #4`.
- Sending `ESC O R` immediately detached/ended that PTY client instead of
  producing a clean F3 split signal. Because `ESC [13~` did split right in the
  focused rerun, this is recorded as a terminal-sequence caveat for the Codex
  PTY rather than a confirmed NoMux binding failure.

Remaining manual validation:

- F2/F3/F4/F5/F6/F7/F8/F10 in real terminals with physical keys, including
  terminals that send SS3 function-key sequences.
- F6 close-pane confirmation and postconditions in a real attached terminal.
- SSH reconnect after disconnect.
- Nested tmux and nested Zellij.
- Full-screen pane programs: `nvim`, `less`, `htop`, REPL, and AI CLI if
  available.
- macOS Terminal.app.
- iTerm2.
- Terminal copy and scrollback fallback.

## 2026-06-02 Repeatable PTY F-Key Smoke Helper

Result:

- Overall: Pass for the repeatable helper in the Codex Linux PTY environment.
- Release impact: improves repeatability of bounded attached-client smoke
  coverage, but does not close the real terminal, SSH, nested mux, macOS, or
  full-screen pane-program release gates.

Environment:

- OS environment: Linux Codex PTY
- Backend: `zellij 0.43.1`
- NoMux binary: `target/debug/nomux`
- NoMux version: `0.1.0`
- NoMux commit before script-only change: `4d514c2`
- Helper: `scripts/manual/pty_fkey_smoke.py`

Commands and interaction:

```bash
scripts/manual/pty_fkey_smoke.py --help
scripts/manual/pty_fkey_smoke.py
```

Observed helper output:

```text
NOMUX_HOME=/tmp/nomux-pty-smoke.wqy2qsgs
NoMux binary=/home/os/Dropbox/projects/nomux/target/debug/nomux
send F2 SS3
send F3 CSI
send F4 CSI
send F7 CSI
send F8 CSI
send F8 CSI restore
send F6 CSI
send F10 CSI
pty-fkey-smoke	running	/tmp/nomux-pty-smoke.wqy2qsgs/layouts/simple.kdl	nomux-3ee1ce80-4e9a-445d-bcf5-00c3732de188	2 panes	shell, actions
PTY F-key smoke passed.
```

What the helper asserts:

- NoMux action bar appears in an attached PTY.
- `F2` sent as `ESC O Q` creates a visible new pane.
- `F3` sent as `ESC [13~` creates a visible split.
- `F4` sent as `ESC [14~` creates a visible split.
- `F7` triggers a screen repaint after focus movement.
- `F8` zooms a pane with the NoMux action/help content visible.
- A second `F8` restores the pane layout.
- `F6` closes a focused idle temporary pane while the session remains usable.
- `F10` detaches cleanly and leaves the workspace listed as running.
- Cleanup kills the temporary workspace and removes the temporary
  `NOMUX_HOME`.

Remaining F6 limitation:

- This helper only covers idle-pane close in a temporary PTY workspace. It does
  not prove running-pane confirmation/clarity in real terminals or full-screen
  programs.

## 2026-06-02 Linux PTY Attached Detach Smoke

Environment:

- OS environment: Linux Codex PTY
- Backend: `zellij 0.43.1`
- NoMux state: isolated temporary `NOMUX_HOME`

Commands and interaction:

```bash
NOMUX_HOME=/tmp/tmp.Ou8uWVgNNW target/debug/nomux new --layout simple local-pty
# dismissed Zellij first-run overlay with Esc
# sent F10 as ESC [21~
NOMUX_HOME=/tmp/tmp.Ou8uWVgNNW target/debug/nomux sessions
NOMUX_HOME=/tmp/tmp.Ou8uWVgNNW target/debug/nomux kill local-pty --yes
```

Result:

- The attached Zellij client opened in the PTY and displayed the NoMux action
  bar with `F10 Detach`.
- Sending F10 detached the client and Zellij printed `Bye from Zellij!`.
- `nomux sessions` then showed `local-pty` as `running` with the generated
  `simple.kdl` layout and pane summary `shell, actions`.
- The test workspace was removed with `nomux kill local-pty --yes`.

Follow-up fix:

- A bare `nomux` run from a non-TTY with one running workspace tried to auto
  attach and Zellij failed with `ENOTTY`.
- NoMux now auto-attaches only when stdin is a terminal. In non-TTY contexts it
  lists the running workspace and prints `Attach with: nomux attach <name>`.
- Regression coverage:
  `cargo test --test cli_smoke default_command_lists_single_running_workspace_when_not_a_terminal`.

## 2026-06-01 Phase 3 Automated Status

Automated verification:

```bash
cargo fmt --check
cargo test
git diff --check
```

Result:

- Phase 3 CLI surfaces are covered by automated tests: fuzzy picker, command
  history, pane presets, layout previews, session summaries, contextual help,
  and mouse-disabled fallback.
- Non-interactive dogfood validation is repeatable through
  `scripts/manual/phase0_validation.sh`.
- `scripts/manual/phase0_validation.sh` now runs every command under a timeout
  and asserts expected success/failure text for invalid config, missing
  attached client guards, duplicate workspace rejection, running-workspace
  cleanup refusal, palette session discovery, terminal fallback help,
  unsupported CLI detach, and stale cleanup after an external backend kill.
- The timeout wrapper now falls back from GNU `timeout` to `gtimeout` or
  Python `subprocess.run(..., timeout=...)`; the Python path was verified with
  `NOMUX_VALIDATION_FORCE_PYTHON_TIMEOUT=1 scripts/manual/phase0_validation.sh`.
- `scripts/manual/phase0_validation.sh` rejects pre-existing `nomux-*` Zellij
  backend sessions unless `NOMUX_VALIDATION_ALLOW_EXISTING_NOMUX_SESSIONS=1`
  is set, because global Zellij state can otherwise appear as unmanaged
  sessions in an isolated `NOMUX_HOME` run.
- `scripts/manual/phase0_validation.sh` and `scripts/manual/pty_fkey_smoke.py`
  serialize through a shared temporary lock so concurrent validation runs cannot
  create cross-run `nomux-*` backend contamination.
- SSH and physical terminal validation now have a concrete checklist in
  `scripts/manual/ssh_validation.md`.
- Manual validation remains required for SSH, small terminals, physical F-key
  behavior, and interactive pane programs.

## 2026-06-01 Phase 4 Daemon Decision

Decision artifact:

```text
prompts/daemon-decision.md
```

Result:

- No local daemon is implemented now.
- Current needs are covered by NoMux metadata, Zellij backend queries, generated
  config/keybindings, and explicit CLI commands.
- The remaining known gaps are manual terminal validation gaps, not
  daemon-required behavior.
- Future daemon triggers, privacy boundaries, lifecycle behavior, and graceful
  degradation requirements are documented before any daemon work begins.

## 2026-06-01 Manual Validation Artifacts

Created:

```text
scripts/manual/phase0_validation.sh
scripts/manual/ssh_validation.md
```

Executed:

```bash
scripts/manual/phase0_validation.sh
```

Environment:

- OS environment: Linux container/local terminal
- Backend: `zellij 0.43.1`
- NoMux state: isolated temporary `NOMUX_HOME`

Result:

- Built the binary with `cargo build`.
- Verified `nomux version`, default no-session start path, `doctor`, `NO_COLOR`
  plus `TERM=dumb`, layout list/preview, saved command listing/picker, pane
- preset listing, palette queries, palette help, and compact ASCII action bar
  output.
- Verified saved-command no-match copy and duplicate workspace rejection.
- Created detached `phase0-dev` and `monitor` workspaces with the real backend.
- `nomux sessions` showed both workspaces as running with pane summaries.
- Killed `phase0-dev` through NoMux and killed `monitor` externally through
  Zellij, then verified stale metadata reporting and `nomux cleanup monitor
  --yes`.
- The final session list was empty.

Still requires human-attached validation:

- physical F2/F3/F4/F5/F6/F7/F8/F10 behavior,
- SSH reconnect after disconnect,
- nested tmux/Zellij behavior,
- full-screen pane programs such as `nvim`, `less`, `htop`, and REPLs.

## 2026-06-01 Linux Local Backend Smoke

Environment:

- OS environment: Linux container/local terminal
- Backend: `zellij 0.43.1`
- NoMux state: isolated temporary `NOMUX_HOME`

Commands:

```bash
tmp_home=$(mktemp -d)
NOMUX_HOME="$tmp_home" target/debug/nomux start monitor --detach
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
NOMUX_HOME="$tmp_home" target/debug/nomux kill monitor --yes
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
rm -rf "$tmp_home"
```

Result after fix:

```text
Started workspace monitor (...)
Reconnect with: nomux attach monitor
Tip: NoMux sessions show F-key actions. Press F10 to detach.
monitor running /tmp/.../layouts/monitor.kdl nomux-...
Killed workspace monitor
No NoMux workspaces found.
```

Finding:

- Initial run falsely showed the new monitor workspace as `stale`.
- Cause: `zellij list-sessions` colorizes session names with ANSI escape codes.
- Fix: NoMux now requests `zellij list-sessions --no-formatting` for backend
  calls and still strips ANSI escape sequences defensively before parsing
  session names.
- Regression coverage: `tests/zellij_parse.rs`.

Remaining manual validation:

- Interactive attach/detach flow in a real terminal.
- SSH terminal.
- Existing tmux session.
- Existing Zellij session.
- Full-screen pane programs (`nvim`, `less`, `htop`, REPL).

Generated config validation:

- NoMux materializes `NOMUX_HOME/zellij/config.kdl`.
- `zellij --config <generated-config> setup --check` accepted equivalent
  F-key bindings for `NewPane`, split right/down, rename pane, close focus,
  and `Detach`.
- A local detached monitor smoke using the generated config showed `monitor`
  as `running`, then `nomux kill monitor --yes` removed the backend session.
- Human terminal validation of the physical F-key behavior is still required.

## 2026-06-01 Phase 2 Pane Actions

Automated verification:

```bash
cargo test --test cli_smoke --test control_executor
```

Backend/config validation:

```bash
zellij --config "$NOMUX_HOME/zellij/config.kdl" setup --check
```

Result:

- `nomux action resize increase right` dispatches `zellij action resize increase right`.
- `nomux action zoom` dispatches `zellij action toggle-fullscreen`.
- `nomux action focus-next` dispatches `zellij action focus-next-pane`.
- `nomux action focus left` dispatches `zellij action move-focus left`.
- Generated F7/F8 bindings for focus-next and zoom are accepted by Zellij 0.43.1 config validation.

## 2026-06-01 Diagnostics And Stale Cleanup

Environment:

- OS environment: Linux container/local terminal
- Backend: `zellij 0.43.1`
- NoMux state: isolated temporary `NOMUX_HOME`

Diagnostics commands:

```bash
NO_COLOR=1 TERM=dumb TMUX=/tmp/tmux \
  SSH_CONNECTION='127.0.0.1 123 127.0.0.1 22' \
  NOMUX_HOME="$tmp_home" target/debug/nomux doctor

printf '[ui]\nunicode = "ascii"\n' > "$tmp_home/config.toml"
NOMUX_HOME="$tmp_home" target/debug/nomux doctor
```

Result:

- `doctor` reported Zellij `0.43.1`.
- Missing config and metadata were described as defaults/first-run creation.
- `TERM=dumb`, `NO_COLOR`, SSH, and tmux were reflected in terminal warnings.
- `unicode = "ascii"` config parsed successfully.

Stale cleanup commands:

```bash
NOMUX_HOME="$tmp_home" target/debug/nomux start monitor --detach
zellij kill-session "$backend_session"
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
NOMUX_HOME="$tmp_home" target/debug/nomux cleanup monitor --yes
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
```

Result:

- After external backend kill, `nomux sessions` showed `monitor` as `stale`.
- The sessions output printed the cleanup command.
- `nomux cleanup monitor --yes` removed metadata.
- A following `nomux sessions` showed no workspaces.

## 2026-06-01 Saved Command CLI

Automated verification:

```bash
cargo test --test cli_smoke --test config_state
```

Result:

- `nomux command list` prints user/project saved commands.
- `nomux command add` and `nomux command remove` update user config.
- `nomux command run` shows the saved command before execution.
- Saved commands execute as direct argv through `zellij action new-pane --`,
  including quoted arguments, apostrophes, and backslashes, without implicit
  `sh -lc`.
- Unknown saved commands fail before backend action.
- `doctor` reports invalid project config and config validation names the
  offending file path instead of allowing project overrides to mask invalid
  user config.

## 2026-06-01 Phase 2 Pane Navigation Actions

Automated verification:

```bash
cargo test --test control_actions --test control_executor --test cli_smoke --test layout_resolution
```

Result:

- `nomux action focus-next`, `focus-previous`, `focus <direction>`,
  `resize <increase|decrease> [direction]`, and `zoom` dispatch to Zellij
  action commands.
- The action help and 80-column action bar expose focus-next and zoom.
- Generated NoMux Zellij config binds `F7` to `FocusNextPane` and `F8` to
  `ToggleFocusFullscreen`.

## 2026-06-01 Command Picker

Automated verification:

```bash
cargo test --test cli_smoke command_pick
```

Result:

- `nomux command pick` lists saved commands and a generic custom-command path
  without waiting for terminal input.
- `nomux command pick --query <text>` filters saved commands and clearly
  distinguishes no matches from empty saved-command config.
- The picker surface avoids promoting AI-specific tools to top-level product
  identity.
- `nomux command pick --run <name> --workspace <workspace>` reuses saved command
  execution and opens a new pane.

## 2026-06-01 Command History

Automated verification:

```bash
cargo test --test cli_smoke command_run_shows_saved_command_and_executes_without_shell_wrapper
cargo test --test cli_smoke command_pick_run_executes_selected_saved_command
```

Result:

- Saved command launches append to local command history after the backend pane
  action succeeds.
- `nomux command history` prints recent launches with saved command name,
  requested workspace, and command text.
- History covers direct `command run` and `command pick --run` paths.
- History remains local NoMux metadata and does not store terminal output,
  command output, environment variables, or secrets.

## 2026-06-01 Pane Presets

Automated verification:

```bash
cargo test --test config_state pane_presets
cargo test --test cli_smoke preset
```

Result:

- Config supports `[[pane_presets]]` entries with a name and optional command.
- Project pane presets override user presets by name and append project-only
  presets.
- `nomux pane preset list` and the shorter `nomux preset list` show shell and
  command presets.
- `nomux pane preset run <name>` and `nomux preset run <name>` open either a
  new shell pane or a direct-argv command pane without implicit `sh -lc`.

## 2026-06-01 Unified Palette

Automated verification:

```bash
cargo test --test cli_smoke palette
```

Result:

- `nomux palette --query <text>` searches core actions, running NoMux
  workspaces, saved commands, pane presets, built-in layouts, and help topics.
- Palette rows show the kind, label, and exact command a user can run.
- `nomux palette --run <query> --workspace <workspace>` reuses the existing
  execution path for a matching pane preset.
- The palette is a Phase 3 discovery surface; it does not replace the default
  `nomux` reconnect lobby or `nomux sessions`.
- This closes the Phase 3 gap where `nomux command pick` was only a
  saved-command picker, not a general zero-memorization operation surface.

## 2026-06-01 Mouse Action Bar Decision

Automated verification:

```bash
cargo test --test cli_smoke action_bar_remains_keyboard_first_when_mouse_is_disabled
```

Result:

- With `ui.mouse = "disabled"`, `nomux action bar` still exposes keyboard-first
  labels such as `F2 New` and `F10 Detach`.
- The current CLI-rendered action bar does not claim clickable behavior.
- True mouse-click dispatch requires an in-session Zellij plugin or equivalent
  event receiver; it is deferred until that plugin is justified and scoped.

## 2026-06-01 Phase 2 Workflow Smoke

Environment:

- OS environment: Linux container/local terminal
- Backend: `zellij 0.43.1`
- NoMux state: isolated temporary `NOMUX_HOME`

Commands:

```bash
cargo build
NOMUX_HOME="$tmp_home" target/debug/nomux command add tests -- cargo test
NOMUX_HOME="$tmp_home" target/debug/nomux command add server --long-running -- cargo run
NOMUX_HOME="$tmp_home" target/debug/nomux command list
NOMUX_HOME="$tmp_home" target/debug/nomux command pick
NOMUX_HOME="$tmp_home" target/debug/nomux new --layout dev --detach phase2-dev
NOMUX_HOME="$tmp_home" target/debug/nomux start monitor --detach
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
NOMUX_HOME="$tmp_home" target/debug/nomux kill phase2-dev --yes
NOMUX_HOME="$tmp_home" target/debug/nomux kill monitor --yes
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
```

Result:

- `command list` showed `tests` and long-running `server`.
- `command pick` showed saved commands and the generic custom-command path.
- `new --layout dev --detach phase2-dev` created a detached dev workspace.
- `start monitor --detach` created a detached monitor workspace.
- `sessions` showed both `phase2-dev` and `monitor` as running with materialized
  `dev.kdl` and `monitor.kdl` layouts.
- `kill ... --yes` removed both backend sessions and final `sessions` showed no
  NoMux workspaces.

Still requires an interactive attached terminal:

- Running `nomux action run -- <custom command>` in a live pane.
- Running `nomux command run <saved>` or `nomux command pick --run <saved>` in
  an attached NoMux workspace.
- Physical F-key validation for F2/F3/F4/F5/F6/F7/F8/F10.

## 2026-06-01 Richer Session Info

Automated verification:

```bash
cargo test --test workspace_commands sessions_include_metadata_backed_pane_summary
cargo test --test cli_smoke sessions_show_metadata_backed_pane_summary
```

Result:

- `WorkspaceSummary` includes metadata-backed pane count and pane label/command
  summaries for managed workspaces.
- `nomux sessions` prints those details for NoMux-managed workspaces.
- Unmanaged backend-only sessions remain explicit as unknown instead of
  inventing pane details.

Still not validated in this environment:

- macOS Terminal.app.
- iTerm2.
- True remote SSH.
- Interactive Zellij attach/detach in a human terminal.
- Full-screen pane programs (`nvim`, `less`, `htop`, REPL).

## 2026-06-02 Kill Workspace Safety Copy

Automated verification:

```bash
cargo test --test workspace_commands kill_requires_confirmation_and_removes_metadata
cargo test --test cli_smoke kill_without_yes_explains_workspace_project_and_consequences
```

Result:

- Unconfirmed `nomux kill <workspace>` refuses before calling the backend.
- The refusal names the workspace, shows the project path when known, warns
  that running commands will terminate, and prints the exact
  `nomux kill <workspace> --yes` confirmation command.
- Confirmed `nomux kill <workspace> --yes` still kills the backend session and
  removes NoMux metadata.

## 2026-06-02 Exited Backend Session Status

Automated verification:

```bash
cargo test --test zellij_parse list_sessions_parser_marks_exited_resurrectable_sessions
cargo test --test workspace_commands sessions_do_not_report_exited_backend_sessions_as_running
cargo test --test cli_smoke sessions_show_exited_backend_sessions_without_calling_them_running
```

Result:

- Zellij `list-sessions --no-formatting` rows containing
  `(EXITED - attach to resurrect)` are parsed as exited backend sessions.
- Managed NoMux metadata backed by an exited Zellij session is shown as
  `exited`, not `running`.
- `nomux sessions` explains that exited workspaces are not running and can be
  attached to resurrect or killed to remove the backend session.
- Plain `nomux` does not treat exited sessions as the single running workspace
  auto-attach path because only `ReconciledState::Normal` is auto-attached.

## 2026-06-02 Doctor Stale Metadata Diagnostic

Automated verification:

```bash
cargo test --test cli_smoke doctor_reports_stale_metadata_with_cleanup_hint
cargo test --test cli_smoke doctor_does_not_report_exited_backend_session_as_stale_metadata
```

Result:

- `nomux doctor` still reports metadata directory status.
- When backend sessions can be listed and a metadata file points to a missing
  backend session, `doctor` reports `stale=1`.
- Metadata backed by an exited/resurrectable Zellij session is not reported as
  stale.
- The metadata diagnostic includes the cleanup hint
  `nomux cleanup <name> --yes`.

## 2026-06-02 Manual Validator Locking

Automated verification:

```bash
NOMUX_VALIDATION_FORCE_PYTHON_TIMEOUT=1 scripts/manual/phase0_validation.sh
scripts/manual/pty_fkey_smoke.py
```

Result:

- The non-interactive Phase 0 validator and bounded PTY F-key smoke both use a
  shared temporary validation lock before creating real `nomux-*` Zellij
  backend sessions.
- The PTY smoke prints the lock path in its evidence output.
- Both validators release the lock during cleanup.

## 2026-06-02 Linux PTY Pane Program Smoke

Environment:

- Host: Codex Linux PTY
- Base commit: `5fb9d91`; change set under validation adds the pane-program
  smoke helper and related docs/tests.
- Helper: `scripts/manual/pty_program_smoke.py`
- Scope: bounded automated PTY smoke, not human-attached terminal validation

Commands:

```bash
cargo test --test manual_validation_scripts
scripts/manual/pty_program_smoke.py --self-test
scripts/manual/pty_program_smoke.py --dry-run
scripts/manual/pty_program_smoke.py
```

Observed output summary:

```text
run vim: full-screen editor
run less: full-screen pager
run htop: full-screen monitor
run python3: REPL
run node: REPL
probe vim: full-screen editor
probe less: full-screen pager
probe htop: full-screen monitor
probe python3: REPL
probe node: REPL
PTY pane-program smoke passed.
```

Result:

- Overall: Partial pass
- Release impact: does not close the human-attached matrix rows, but reduces
  risk before manual full-screen pane-program validation.
- Full-screen pane-program behavior: bounded PTY smoke passed for `vim`,
  `less`, `htop`, Python REPL, and Node REPL.
- Detach after pane-program probes: `F10` detached and `nomux sessions` still
  listed the workspace as running before cleanup.

Remaining manual validation:

- Real terminal copy/scrollback usability while full-screen pane programs are
  focused.
- Physical F-key bytes and matching behavior in Linux terminal, macOS
  Terminal.app, iTerm2, VS Code terminal, xterm-compatible terminals, SSH,
  nested tmux, and nested Zellij.
- AI CLI pane-program validation where an interactive AI CLI is available and
  safe to exercise manually.

## 2026-06-02 Attach And Release Gate Hardening

Automated verification:

```bash
cargo test --test workspace_commands
cargo test --test cli_smoke palette_run_detach_points_to_f10_instead_of_unsupported_action_api
scripts/manual/validation_report.sh --self-test
scripts/manual/release_gate.sh --self-test
```

Result:

- `nomux attach <workspace>` now allows metadata-backed exited Zellij sessions
  to attach/resurrect instead of contradicting the `nomux sessions` guidance.
- `nomux attach` without a selector chooses the only attachable metadata-backed
  workspace when stale metadata is also present.
- The palette still discovers detach, but `nomux palette --run detach` now
  points users to the working `F10` binding instead of attempting the
  unsupported Zellij action API.
- The release gate now rejects duplicate required matrix rows, duplicate
  validation-log anchors, row/evidence anchor mismatches, `N/A` outside known
  non-applicable cells, and scoped cells without matching `Scoped:` evidence.

## 2026-06-02 Linux Nested Mux Smoke

Environment:

- Host: Codex Linux PTY
- Helper: `scripts/manual/nested_mux_smoke.py`
- Available muxes: `tmux 3.4`, `zellij 0.43.1`
- Scope: bounded automated nested-mux smoke, not human-attached nested-mux
  validation

Commands:

```bash
cargo test --test manual_validation_scripts
scripts/manual/nested_mux_smoke.py --self-test
scripts/manual/nested_mux_smoke.py --dry-run
scripts/manual/nested_mux_smoke.py
```

Observed output summary:

```text
run tmux: real nested tmux session
run zellij-env: nested Zellij diagnostic env smoke
probe tmux: real nested tmux session
tmux nested smoke passed.
probe zellij-env: nested Zellij diagnostic env smoke
zellij-env nested diagnostic smoke passed.
Nested mux smoke passed.
```

Result:

- Overall: Partial pass
- Release impact: does not close the human-attached `Existing tmux session` or
  `Existing Zellij session` matrix rows, but reduces nested-mux regression risk.
- Existing tmux behavior: bounded smoke created a tmux session, confirmed
  `nomux doctor` reports `tmux=true` and `nested-mux`, created a detached NoMux
  workspace from inside tmux, listed it as running, and killed it cleanly.
- Existing Zellij behavior: bounded diagnostic smoke confirmed `nomux doctor`
  reports `zellij=true` and `nested-mux` when `ZELLIJ` is present. Real nested
  Zellij interaction still requires a human-attached terminal.

Remaining manual validation:

- Physical F-key bytes and behavior inside existing tmux.
- Physical F-key bytes and behavior inside existing Zellij.
- Nested mux copy/scrollback, small terminal, full-screen pane-program, and
  human discoverability behavior.

## 2026-06-02 Guided Default Lobby

Automated verification:

```bash
cargo test --test cli_smoke default_lobby
cargo test --test cli_smoke sessions_command_remains_plain_tabular_without_lobby_chrome
cargo test --test workspace_commands default_action_shows_lobby_when_running_workspace_has_recovery_rows
```

Result:

- Bare `nomux` with multiple running workspaces now shows a guided lobby with
  exact `nomux attach <workspace>` commands instead of only tabular metadata.
- Bare `nomux` with exited or stale metadata now shows exact resurrect, kill,
  or cleanup commands next to the relevant row.
- Guided lobby rows are ordered by actionability: running, exited, stale, then
  unmanaged backend sessions.
- `nomux sessions` remains plain tabular output without lobby-only labels, so
  existing script-oriented inspection stays stable.

## 2026-06-02 Narrow Action Bar Detach Cue

Automated verification:

```bash
cargo test --test control_executor action_bar_shortens_to_fit_width_and_ascii_mode
cargo test --test cli_smoke action_bar_supports_ascii_and_small_width
```

Result:

- The compact action bar still fits within the requested width.
- At narrow ASCII widths, the fallback now preserves a concrete `F10` detach
  cue instead of collapsing to only generic `Actions` / `Help` text.
- Release impact: improves small-terminal discoverability, but does not close
  the real-terminal small-width matrix rows because physical terminal rendering
  and function-key delivery still require human-attached validation.

## 2026-06-02 Supplemental Smoke Gate Guard

Automated verification:

```bash
scripts/manual/release_gate.sh --self-test
scripts/manual/release_gate.sh
```

Result:

- The release gate self-test now covers the supplemental `Codex Linux PTY
  smoke` matrix row.
- Supplemental bounded-smoke cells must remain `Partial pass...` or
  `N/A: bounded smoke only`; they cannot be promoted to `Pass` or `Scoped:`
  release cells.
- Supplemental evidence links must point to existing validation-log anchors.
- The real release gate still blocks on the required human-attached matrix
  rows, so bounded smoke evidence cannot accidentally make the MVP look
  release-ready.

## 2026-06-02 Linux PTY Small Terminal Smoke

Environment:

- Host: Codex Linux PTY
- Helper: `scripts/manual/pty_small_terminal_smoke.py`
- PTY dimensions: 40 columns x 12 rows
- Scope: bounded automated narrow PTY smoke, not human-attached small-terminal
  validation

Commands:

```bash
cargo test --test manual_validation_scripts
scripts/manual/pty_small_terminal_smoke.py --self-test
scripts/manual/pty_small_terminal_smoke.py --dry-run --cols 36 --rows 10
scripts/manual/pty_small_terminal_smoke.py
```

Observed output summary:

```text
small terminal dimensions=40x12
send F10 CSI
pty-small-terminal-smoke	running	...	2 panes	shell, actions
PTY small-terminal smoke passed.
```

Result:

- Overall: Partial pass
- Release impact: reduces small-terminal regression risk, but does not close
  the real-terminal small-width matrix rows.
- The 40x12 attached PTY showed a NoMux/action cue, accepted the `F10` detach
  sequence, and left the workspace listed as running before cleanup.

Remaining manual validation:

- Real terminal resizing and visual legibility.
- Physical F-key delivery at narrow sizes.
- Copy/scrollback behavior in real terminal emulators while narrow.

## 2026-06-02 Interactive Validation Wrapper

Automated verification:

```bash
cargo test --test manual_validation_scripts interactive_validation
bash -n scripts/manual/interactive_validation.sh scripts/manual/preflight_validation.sh
scripts/manual/interactive_validation.sh --dry-run --label "Linux local terminal" --nomux-bin target/debug/nomux
```

Result:

- Overall: Partial pass
- Release impact: reduces manual dogfood setup friction, but does not close any
  required release-gate matrix row.
- `scripts/manual/interactive_validation.sh` prints the target row, binary
  under test, evidence-template command, human checklist location, apply
  command, and final release-gate command.
- The helper explicitly states that it supports human-attached terminal
  validation and does not mark matrix rows as pass.
- `scripts/manual/preflight_validation.sh` now includes the wrapper self-test so
  future preflight runs catch wrapper regressions before manual dogfood testing.

## 2026-06-02 Matrix Apply Strictness

Automated verification:

```bash
cargo test --test manual_validation_scripts apply_validation_result
python3 -m py_compile scripts/manual/apply_validation_result.py
scripts/manual/apply_validation_result.py --self-test
scripts/manual/release_gate.sh --self-test
```

Result:

- Overall: Partial pass
- Release impact: prevents the matrix updater from writing rows that the
  release gate would immediately reject, but does not close any required
  human-attached dogfood row.
- `scripts/manual/apply_validation_result.py` now rejects `Pass` cells with
  placeholder evidence summaries.
- It rejects `F-key actions = Pass` unless the validation section includes a
  complete physical-key byte and observed-behavior table for F2/F3/F4/F5/F6/F7/F8/F10.
- Scoped matrix cells now require an explicit `- Scoped: ...` decision line;
  the scoped value appearing only inside the Matrix Cell Evidence table is not
  enough. `scripts/manual/release_gate.sh --self-test` covers the same rule.
