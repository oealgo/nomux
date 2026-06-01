# Validation Log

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
- Fix: NoMux now strips ANSI escape sequences before parsing session names.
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

Still not validated in this environment:

- macOS Terminal.app or iTerm2.
- True remote SSH.
- Interactive Zellij attach/detach in a human terminal.
- Full-screen pane programs (`nvim`, `less`, `htop`, REPL).
