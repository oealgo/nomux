# Plugin Mouse And Focus Probe

Manual validation checklist for the Phase 3.5B NoMux app-shell plugin spike.
Run this in a real attached terminal, not only through a bounded `script(1)`
probe, because focus return and mouse delivery depend on the terminal and
Zellij client.

## Environment

- Zellij 0.44.3
- Plugin target: `wasm32-wasip1`
- Plugin artifact:
  `plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm`

## Build

```bash
rustup target add wasm32-wasip1
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
```

## Run

From a real attached Zellij session:

```bash
scripts/manual/plugin_runtime_probe.sh --skip-build
```

If you need to inspect the raw command, run:

```bash
scripts/manual/plugin_runtime_probe.sh --dry-run
```

For render-dimension debugging, pass `debug=true` through the Zellij plugin
configuration path used during the placement probe.

## Required Observations

Record each item as Pass, Fail, or Blocked with terminal name and dimensions:

- `scripts/manual/plugin_runtime_probe.sh --dry-run` prints the expected
  artifact path and exact `start-or-reload-plugin` command,
- click `Help` selects the Help menu and updates the status row,
- click `Session -> Workspaces...` opens a large workspace-manager pane running
  `nomux workspaces`,
- the workspace manager shows running/recent/stale rows, marks the current
  workspace when known, and exposes switch, new, kill selected, kill all except current, cleanup stale, refresh, and close actions,
- pressing `Q` in the workspace manager closes the floating pane,
- stale session rows stay visible and show a cleanup recovery command instead
  of running destructive cleanup without confirmation,
- click `Pane` shows New, Split, Focus, Zoom, and Close operations,
- click `Pane -> Close pane` asks for confirmation before closing,
- click `Commands -> Command palette` loads configured command and saved prompt
  rows from `nomux action menu --json --plugin-release`,
- safe configured commands open in a new command pane,
- destructive/config-confirmed command rows ask for Enter confirmation,
- saved prompt rows insert text into the target terminal as expected,
- `Alt+M` opens menu navigation,
- arrows move category/row selection,
- Enter activates the selected item,
- `F10` detaches and `nomux` can reconnect to the session,
- Esc closes dropdown,
- after Esc, shell typing works normally,
- resizing terminal changes rendered width,
- focus returns to the previously focused terminal pane after closing menu mode,
- mouse disabled mode does not make static fallback controls look clickable.

## Permission Prompt

If Zellij asks for plugin permissions, record whether the prompt names only:

- `OpenTerminalsOrPlugins`,
- `ChangeApplicationState`,
- `RunCommands`,
- `WriteToStdin`.

Any additional permission request should be recorded as a failure for this
spike unless the code and README explain why it is needed.

## Notes

This checklist proves attached-client runtime behavior only. If any item fails,
keep `ui.app_shell = "auto"` falling back cleanly when the WASM artifact is
absent, and record the blocker in `docs/validation-log.md`.

Current packaging decision:

- release archives bundle the plugin and the one-command installer copies it,
- generated layouts use the plugin automatically when
  `$NOMUX_HOME/plugins/nomux_app_shell.wasm` exists,
- generated layouts use the compact fallback strip when the artifact is absent,
- local/source installs build and copy the plugin artifact.

## App-shell first-click delivery

1. Start a fresh workspace: `nomux new mouse-first-click`.
2. Click inside the shell pane so shell has focus.
3. Click `Split >` once in the app-shell status row.
4. Record whether the first click both focuses the app shell and dispatches
   split, or only focuses the app shell.
5. If no split happens, click `Split >` a second time.
6. Record whether the second click dispatches split.
7. Run `zellij action list-panes --json --geometry --state --tab --all` and
   record terminal pane geometry.

Pass criteria:

- Best case: first click dispatches the action.
- Acceptable fallback: first click visibly focuses controls, second click
  dispatches, and status text explains that controls are focused.
- Failure: first click appears ignored and status gives no useful guidance.
