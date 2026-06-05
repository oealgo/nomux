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

- renders a compact top app shell with a menu row and one detail/action row by
  default, avoiding an empty reserved tab row in ordinary one-tab sessions,
- shows `Session`, `Pane`, `Tabs`, `Layout`, `Commands`, and `Help` menus,
- supports `Alt+M`, arrows, `Enter`, `Esc`, and left-click menu selection,
- reads generated layout configuration such as `workspace_name`,
- subscribes to live Zellij tab, pane, and mode state,
- shows a compact right-aligned tab indicator such as `Tab 1/1 shell` or
  `Tab 2/5 server` on the menu row when tab data is known,
- keeps session/pane status and common actions on the visible detail row
  without rendering full tab lists in idle mode,
- lets users click the tab indicator to open a floating `nomux tabs
  --interactive` manager, and click `+ Tab`, `Split >`, `Split v`, `Prev`,
  `Next`, and `Leave F10`,
- exposes direct layout actions for `2 columns`, `2 rows`, `2x2 grid`, and
  `Reset`; these apply exact tab shapes, while `Split >` and `Split v` add
  panes without replacing the current shape,
- uses `Zellij Sessions...`, `New Session`, `Leave running`, and `Kill session`
  language for session actions,
- opens Zellij's native session manager from the Session menu and Zellij's
  native layout manager from the Layout menu,
- exposes a confirmed `Kill session` action for stopping and exiting the
  current NoMux session,
- renders clickable close-pane and close-tab confirmation buttons,
- directly dispatches proven/simple Zellij actions such as detach, focus next,
  zoom, and tab navigation, and uses targeted command bridges where the action
  must preserve the app shell or a specific terminal-pane target,
- keeps a compact NoMux metadata session picker implementation available for
  compatibility paths, while the default Session menu delegates broad
  switching/reconnect flows to Zellij's native session manager,
- loads a Commands picker from `nomux action menu --json --plugin-release`,
  opens configured commands in a new command pane, and inserts saved prompt
  text through stdin,
- keeps rename and destructive stale-cleanup flows as visible hints until their
  attached-client runtime behavior is validated.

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

Tab display contract: the app shell remains two rows. Row 1 is the menu bar and
may include a right-aligned compact tab indicator (`Tab 2/5 server`) when tab
data is known. Row 2 is the status/action row and must not render full tab
lists in idle mode. Clicking the tab indicator opens `nomux tabs --interactive`
in a floating pane.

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
| Pane -> New pane | targeted bridge: remember the last focused terminal pane, run `zellij action focus-pane-id terminal_<id> && zellij action new-pane --direction right` | RunCommands | needs a known terminal pane target; otherwise asks the user to click a terminal pane first | Opening a new pane next to terminal pane N |
| Pane -> Split Right | targeted bridge: remember the last focused terminal pane, run `zellij action focus-pane-id terminal_<id> && zellij action new-pane --direction right` | RunCommands | needs a known terminal pane target; otherwise shows F3 fallback | Splitting terminal pane N right |
| Pane -> Split Down | targeted bridge: remember the last focused terminal pane, run `zellij action focus-pane-id terminal_<id> && zellij action new-pane --direction down` | RunCommands | needs a known terminal pane target; otherwise shows F4 fallback | Splitting terminal pane N down |
| Pane -> Focus Next | direct Zellij plugin API | none expected | none | Could not focus next pane |
| Pane -> Zoom | direct Zellij plugin API if available; otherwise keep CLI fallback text | none expected | none | Press F8 to zoom |
| Pane -> Close Pane... | direct Zellij plugin API after clickable confirmation | ChangeApplicationState | `[Cancel]` or `[Close pane]` | Close pane dispatched |
| Tabs -> New | narrow `nomux action --workspace <current> new-tab` bridge so the new tab includes the app shell and avoids ambiguous workspaces | RunCommands | none | Opened a new NoMux tab or actionable failure |
| Tabs -> Next/Previous | direct Zellij plugin API | ChangeApplicationState | none | Moved to tab |
| Top-row tab indicator | opens a floating pane with `zellij action new-pane --floating --close-on-exit -- nomux tabs --interactive` | RunCommands | press `Q` in the manager to close it, or select a tab and press Enter | Opening tab manager |
| Tabs -> Close Tab... | direct Zellij plugin API after clickable confirmation | ChangeApplicationState | `[Cancel]` or `[Close tab]` | Close tab dispatched |
| Layout -> 2 columns/2 rows/2x2 grid/Reset | narrow `nomux action --workspace <current> layout <shape>` bridge using the configured app-shell surface; applies an exact active-tab shape instead of retaining extra terminals | RunCommands | none | Layout changed or actionable failure |
| Session -> Zellij Sessions... | native Zellij manager bridge: `zellij action launch-or-focus-plugin --floating --move-to-focused-tab zellij:session-manager` | RunCommands | none | Could not open Zellij session manager |
| Session -> Leave running | direct Zellij plugin API | ChangeApplicationState | none | Left session running |
| Session -> Kill session... | narrow `nomux kill <current-session> --yes` compatibility bridge | RunCommands | `[Cancel]` or `[Kill session]` | Kills and exits the current session, or reports an actionable failure |
| Session -> New Session | narrow `nomux new --switch` bridge; unnamed CLI creation picks a unique default such as `session-2` when `session` already exists, then switches the current Zellij client | RunCommands | none | Could not create session |
| Layout -> Zellij Layouts... | native Zellij manager bridge: `zellij action launch-or-focus-plugin --floating --move-to-focused-tab zellij:layout-manager` | RunCommands | none | Could not open Zellij layout manager |
| Help -> Help | internal plugin panel | none | none | Help unavailable |
| User-defined commands | plugin runs `nomux action menu --json --plugin-release`, renders Commands rows, and opens configured commands in a command pane | RunCommands + OpenTerminalsOrPlugins | config `confirm = true` requires Enter confirmation | Could not load commands |
| Saved prompts | plugin renders saved prompt rows and writes selected prompt text to stdin | WriteToStdin | none | Could not load commands |

Rules:

- Direct plugin dispatch may only cover non-destructive Zellij actions where the
  API is known and the runtime spike confirms focus return.
- Close Pane and Close Tab require explicit confirmation and are clickable.
- Rename Pane stays prompt-only until the plugin prompt surface is implemented
  and manually validated; Rename Tab is intentionally not shown in the plugin
  menu yet.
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
picker loads NoMux sessions, and `F10` detaches. The 2026-06-03 UX update must
be revalidated in a live attached client for session metadata visibility,
one-tab status, compact tab-indicator updates after opening multiple tabs,
clicking the tab indicator to open the floating tab manager, clicking `+ Tab`,
direct layout actions, reset layout, non-normal mode display,
native Zellij session and layout manager launch,
leave/reconnect wording, and confirmation buttons. Resize and
terminal-specific copy behavior remain manual follow-up checks. Run:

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
`fixtures/menu-plugin-release.json` for release-projection documentation. The
runtime plugin does not depend on the CLI crate, but it does run
`nomux action menu --json --plugin-release` and parse the Commands rows at
runtime so configured commands and saved prompts can appear in the app shell.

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
