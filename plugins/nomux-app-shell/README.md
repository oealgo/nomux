# NoMux App Shell Plugin

This crate builds the clickable NoMux app shell for Zellij. Release archives
include its `nomux_app_shell.wasm` artifact so the one-command installer can
install the normal clickable NoMux UI without requiring Rust or Cargo.

## Local Target

Current local environment:

- Zellij 0.44.3
- Rust target installed: `wasm32-wasip1`
- `zellij-tile` crate used by this spike: `0.44.3`

Build command:

```bash
rustup target add wasm32-wasip1
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
```

Expected artifact:

```text
target/wasm32-wasip1/release/nomux_app_shell.wasm
```

The crate is built as a WASI binary target, not only as a `cdylib`, because
Zellij 0.44.x expects the `_start` export as well as plugin exports such as
`load`, `update`, `render`, and `pipe`.

Run manually in an attached Zellij session:

```bash
scripts/manual/plugin_runtime_probe.sh --skip-build
```

The helper builds or reuses the artifact, verifies the path, prints the exact
launch command, and then starts the plugin only when run from an attached
Zellij client. The underlying command is:

```bash
zellij action start-or-reload-plugin file:plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm
```

## Scope

Current integrated behavior:

- renders a compact two-row top app shell,
- shows `Session`, `Pane`, `Tabs`, `Layout`, `Commands`, and `Help` menus,
- supports `Alt+M`, arrows, `Enter`, `Esc`, and left-click menu selection,
- directly dispatches proven/simple Zellij actions such as detach, new pane,
  focus next, zoom, and tab navigation,
- loads a Session picker from `nomux sessions --json` and switches to running
  or exited backend sessions,
- loads a Commands picker from `nomux action menu --json --plugin-release`,
  opens configured commands in a new command pane, and inserts saved prompt
  text through stdin,
- keeps unvalidated layout, rename, and destructive cleanup flows as visible
  hints until their attached-client runtime behavior is validated.

Default NoMux behavior is `ui.app_shell = "auto"`:

- if `$NOMUX_HOME/plugins/nomux_app_shell.wasm` exists, generated layouts use a
  real top plugin pane;
- if it is missing, generated layouts use the compact fallback action strip;
- `ui.app_shell = "plugin"` forces the plugin and errors if the artifact is
  missing;
- `ui.app_shell = "fallback"` forces the non-clickable fallback strip.

Release installs bundle the plugin artifact. Local/source installs build it with
the `wasm32-wasip1` target and copy it to `$NOMUX_HOME/plugins` or the platform
NoMux data directory.

## Permissions

The plugin requests only the permissions needed for its current direct actions:

- `OpenTerminalsOrPlugins`: required to open a new terminal pane from the menu.
- `ChangeApplicationState`: required for actions such as detach, focus, zoom,
  close, tab navigation, and session switching.
- `RunCommands`: required to load `nomux sessions --json` and
  `nomux action menu --json --plugin-release`.
- `WriteToStdin`: required to insert saved prompt text into the focused
  terminal.

The plugin does not request filesystem, web, pane-content, or clipboard
permissions.

## Dispatch Matrix

This matrix is the Phase 3.5F bridge state. It keeps the plugin as a control
surface and uses narrow command execution only for the shared NoMux JSON models.

| Action | Bridge | Required permission | Confirmation or prompt | Failure message |
| --- | --- | --- | --- | --- |
| Pane -> New Shell | direct Zellij plugin API | OpenTerminalsOrPlugins | none | Could not open pane |
| Pane -> Split Right | narrow `zellij action new-pane --direction right` bridge | RunCommands | none | Split right dispatched |
| Pane -> Split Down | narrow `zellij action new-pane --direction down` bridge | RunCommands | none | Split down dispatched |
| Pane -> Focus Next | direct Zellij plugin API | none expected | none | Could not focus next pane |
| Pane -> Zoom | direct Zellij plugin API if available; otherwise keep CLI fallback text | none expected | none | Press F8 to zoom |
| Pane -> Close Pane... | confirmation-only until plugin confirmation UI is validated | none before confirmation | Close needs confirmation | Close needs confirmation |
| Tabs -> New/Next/Previous | direct Zellij plugin API if available; otherwise keep CLI fallback text | none expected | none | Use nomux action tab command |
| Tabs -> Rename Tab | prompt-only until plugin prompt UI is validated | none before prompt | Tab name prompt | Rename needs a tab name |
| Tabs -> Close Tab... | confirmation-only until plugin confirmation UI is validated | none before confirmation | Close needs confirmation | Close needs confirmation |
| Layout -> 2x1/1x2/2x2 | hint-only until the in-plugin layout picker is validated | none | none | Run: nomux action layout <shape> |
| Session -> Detach | direct Zellij plugin API | ChangeApplicationState | none | Press F10 to detach |
| Session -> Attach / Switch... | plugin runs `nomux sessions --json`, renders rows, and uses direct Zellij session switching for running/exited rows | RunCommands + ChangeApplicationState | stale cleanup is shown as a command hint | Could not load sessions |
| Help -> Help | internal plugin panel | none | none | Help unavailable |
| User-defined commands | plugin runs `nomux action menu --json --plugin-release`, renders Commands rows, and opens configured commands in a command pane | RunCommands + OpenTerminalsOrPlugins | config `confirm = true` requires Enter confirmation | Could not load commands |
| Saved prompts | plugin renders saved prompt rows and writes selected prompt text to stdin | WriteToStdin | none | Could not load commands |

Rules:

- Direct plugin dispatch may only cover non-destructive Zellij actions where the
  API is known and the runtime spike confirms focus return.
- Close Pane and Close Tab stay confirmation-only until the plugin confirmation
  surface is implemented and manually validated.
- Rename Pane and Rename Tab stay prompt-only until the plugin prompt surface is
  implemented and manually validated.
- User-defined commands are wired through the Commands picker. They run in a
  new command pane; destructive/config-confirmed entries require an explicit
  Enter confirmation first.
- Saved prompts are inserted as text through `WriteToStdin`; terminal focus
  behavior still needs attached-client validation.
- The plugin must show a short failure message instead of storing command
  output or terminal pane content.

## Runtime Validation

Manual attached validation confirmed on 2026-06-02 that the top app shell
renders in a real Zellij client, `Alt+M` opens the menu from shell focus, menu
mouse clicks reach the plugin after the app-shell pane is focused, the Session
picker loads NoMux sessions, and `F10` detaches. Resize and terminal-specific
copy behavior remain manual follow-up checks. Run:

```bash
scripts/manual/plugin_runtime_probe.sh --skip-build
```

Then complete `scripts/manual/plugin_mouse_probe.md`.

## Shared Menu Projection

The CLI can export a conservative release projection for future plugin menu
rendering:

```bash
nomux action menu --json --plugin-release
```

The projection intentionally does not mean the plugin runtime bridge is ready.
It marks items as `enabled`, `hint_only`, `confirmation_required`,
`prompt_required`, or `unsupported_for_plugin` so unvalidated actions can be
rendered as fallback hints instead of clickable promises.

The plugin crate keeps a small checked-in fixture at
`fixtures/menu-plugin-release.json` and unit tests a non-shipped preview
renderer against it. JSON parsing is test-only through a dev dependency; the
runtime plugin still does not depend on the CLI crate or parse the menu export
in shipped code.

## Build Evidence

On 2026-06-02, this crate built locally with:

```bash
rustup target add wasm32-wasip1
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
```

The artifact was produced at:

```text
plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm
```

Runtime compatibility with Zellij 0.44.3 was manually validated on 2026-06-02.
The crate currently uses `zellij-tile` 0.44.3 because that is the current
published Rust plugin API crate available locally.
