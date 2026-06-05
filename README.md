# NoMux

**NoMux is a beginner-friendly terminal session manager: persistent panes,
tabs, reconnects, and visible controls without the secret-handshake shortcuts.**

If you have ever left a dev server, log tail, test run, SSH shell, REPL, or AI
coding tool running somewhere and then had to remember how to get back to it,
NoMux is for you. It keeps terminal sessions alive and makes the important
operations visible: reconnect, split, open a pane, close a pane, leave work
running, clean up, or inspect what is still alive.

NoMux is built as a convenience layer on top of Zellij. Zellij provides the
terminal multiplexer engine; NoMux adds a simpler command surface, visible
in-session actions, safer destructive prompts, and help you can discover from
`nomux` instead of from memory.

![NoMux terminal session screenshot](docs/assets/nomux-screenshot.svg)

## Install

Install NoMux with one command from a public release:

```bash
curl -fsSL https://raw.githubusercontent.com/oldrichsmejkal/nomux/main/install.sh | sh
```

NoMux uses `zellij` as its terminal session engine. The installer checks
whether `zellij` is on your `PATH` and points you to the next step if it is
missing. NoMux does not silently install or replace Zellij; use the
[official Zellij install docs](https://zellij.dev/documentation/installation.html)
if `nomux doctor` reports that Zellij is unavailable.

After install:

```bash
nomux doctor
nomux
```

## Quick Start

Create or reconnect:

```bash
nomux
nomux demo
nomux new dev
nomux attach dev
nomux sessions
```

Try the demo:

```bash
nomux demo
```

The demo opens a shell, a notes pane, and a sample log so you can try Split,
Tabs, Session actions, and Leave without setting up anything first.

First run shows the basic flow directly:

```text
NoMux keeps terminal sessions running.

Start:
  nomux new dev

Later:
  nomux
  nomux attach dev

Inside a session:
  [F1/?] Help    [F9] Layouts    [F10] Leave
  nomux          Attach or switch later
  nomux new      Start another session
```

Inside a NoMux-created session, visible actions are available through a small
menu and function keys:

```text
NoMux  Session | Pane | Tab | Layout | Commands | Help
Menu Alt+M  Leave F10  + Tab  Split >  Split v  Layout
```

Need help from anywhere:

```bash
nomux help
nomux action help
nomux doctor
```

## What NoMux Adds

- **Reconnect without hunting.** Run `nomux` and see what is still alive,
  stale, exited, or managed by the backend.
- **Use panes without memorizing backend shortcuts.** NoMux-created sessions
  show visible actions like new pane, split, close, focus, zoom, and detach.
- **Keep long-running work alive.** Dev servers, logs, tests, shells, data jobs,
  and AI coding tools can keep running after you detach or disconnect.
- **Stay terminal-native.** It works in normal terminals and is designed for SSH
  workflows.
- **Avoid destructive surprises.** Kill, cleanup, and close-pane operations
  explain what will happen and require explicit confirmation.
- **Beginner-friendly entry point.** `nomux` gives you a simple way to start,
  reconnect, diagnose setup, and find common controls.

NoMux is not an AI-agent launcher. AI tools are just commands inside panes, the
same as shells, logs, tests, REPLs, and servers.

## What Zellij Still Owns

NoMux is not a new terminal multiplexer engine. Zellij owns the actual session
runtime, panes, tabs, layouts, mouse resize/focus behavior, session manager,
layout manager, resurrection, remote/watch/share features, and low-level CLI
actions. NoMux adds friendlier launch, visible controls, safer prompts, and
onboarding around those native Zellij capabilities.

## Compatibility Note

Older NoMux builds used the word `workspace` for managed sessions. Commands
such as `nomux workspaces` are kept as a compatibility alias while the public
language moves toward sessions and native Zellij managers.

## Install Details

The installer downloads a prebuilt `nomux` binary and the clickable app-shell
plugin from GitHub Releases. It places `nomux` in `~/.local/bin` and installs
`nomux_app_shell.wasm` in the NoMux data home so new sessions show the top
clickable menu by default. You do not need Rust, Cargo, Git, or build tools for
the normal install path. The repository and release assets must be public for
anonymous `curl` installs; private development checkouts can install the local
checkout with one command:

```bash
./install.sh --from-source --source-dir .
```

NoMux still has a fallback: if the plugin artifact is missing or you force
`ui.app_shell = "fallback"`, sessions use the compact keyboard-first menu
strip instead of the clickable app shell.

Supported release binaries:

- Linux x86_64,
- macOS Intel,
- macOS Apple Silicon.

If you intentionally want to build from source:

```bash
curl -fsSL https://raw.githubusercontent.com/oldrichsmejkal/nomux/main/install.sh | sh -s -- --from-source
```

Source install requires Rust/Cargo/Git/rustup and builds both the CLI and the
app-shell plugin.

## Who It Is For

- Developers who use SSH and want sessions to survive disconnects.
- People who run editors, dev servers, logs, tests, shells, and AI coding tools
  side by side.
- Researchers and operators who keep long-running terminal jobs alive.
- Anyone who likes the idea of tmux or Zellij but does not want to remember the
  usual hidden shortcut language on day one.

Start a detached monitor session:

```bash
nomux start monitor --detach
```

Clean up deliberately:

```bash
nomux cleanup <workspace> --yes
nomux kill <workspace> --yes
```

Running `nomux` with no sessions shows the start path. With one running NoMux
session it reconnects. With multiple, stale, exited, or unmanaged sessions it
shows a lobby-style list with exact attach, resurrect, cleanup, or backend
inspection commands.

## Current Status

NoMux is an early MVP. It can create, list, attach, kill, and clean up managed
terminal sessions, and it writes small local metadata under `NOMUX_HOME` or the
platform data directory. It uses `zellij` from `PATH`.

NoMux-created sessions use native Zellij tab/status bars plus a clickable
app-shell menu when the plugin is installed. The clickable app-shell menu keeps
common session, pane, tab, layout, command, and help actions visible. If the
plugin artifact is absent, NoMux falls back to a compact keyboard-first action
strip. Both paths keep visible common actions, including `[F10] Leave` to leave
the session running.

## Sessions And Metadata

NoMux stores one JSON metadata file per managed session. The friendly name is
shown by `nomux sessions`; the backend session uses a stable `nomux-<uuid>`
name. This metadata is a convenience layer for friendlier names, clear cleanup
messages, and known layout/pane summaries. Zellij remains the session engine.

For day-to-day session management inside NoMux, use the app-shell `Session`
menu and open `Zellij Sessions...` for the native Zellij session manager. From
a normal shell, use:

```bash
nomux
nomux sessions
```

The older workspace commands remain as compatibility metadata tools for
friendlier names, cleanup, and migration. They are no longer the primary
in-session UI:

```bash
nomux workspaces
nomux workspaces kill-others --current <workspace> --yes
nomux workspaces cleanup-stale --yes
nomux workspaces kill <workspace> --yes
nomux workspaces switch <workspace>
```

That compatibility view shows running, recent/exited, stale, and unmanaged
sessions, and marks the current session when NoMux knows it.

States shown by `nomux sessions`:

- `running`: metadata and backend session both exist,
- `exited`: Zellij reports the session as exited/resurrectable rather than live,
- `stale`: metadata exists but the backend session is gone,
- `unmanaged`: a `nomux-*` backend session exists without NoMux metadata.

When `exited` workspaces are listed, NoMux explains that they are not running
and can be attached to resurrect or killed to remove the backend session.

When metadata includes pane labels or commands, `nomux sessions` also shows the
known pane count and a concise pane summary.

Remove stale metadata explicitly:

```bash
nomux cleanup <workspace> --yes
```

Stop a running workspace and remove its metadata:

```bash
nomux kill <workspace> --yes
```

Without `--yes`, destructive commands refuse and print the exact confirmation
command. `nomux kill <workspace>` names the workspace, shows the project path
when known, and warns that running commands will terminate. `nomux cleanup
<workspace>` says it only removes stale metadata. `nomux action close-pane`
warns that the focused pane command may terminate.

## Layouts

Built-in layouts are materialized into `NOMUX_HOME/layouts` before Zellij is
called:

- `simple`: one shell session with native Zellij bars and the NoMux app shell,
- `default`: shell plus server/tests panes with the same app shell,
- `dev`: editor/shell plus server/tests panes with the same app shell,
- `monitor`: basic detached monitor session,
- `grid`: four shell panes with the same app shell.

`nomux start monitor --detach` creates a session named `monitor` and prints
the reconnect command.

Preview available layouts:

```bash
nomux layout list
nomux layout preview dev
```

Inside a NoMux session, `F9` opens the layout help panel. `Alt+1`, `Alt+2`, and
`Alt+4` try to apply side-by-side, stacked, and grid layouts when the installed
Zellij supports runtime layout override. If those keys do not arrive in your
terminal, use the CLI fallback:

```bash
nomux action layout 2x1
nomux action layout 1x2
nomux action layout 2x2
```

## Config

NoMux reads user config from `config.toml` under `NOMUX_HOME` or the platform
data directory. It also reads project config from `.nomux/config.toml` in the
current working directory.

Precedence is:

1. CLI flags, such as `nomux new --layout ...`,
2. project config at `.nomux/config.toml`,
3. user config under `NOMUX_HOME` or the platform data directory,
4. built-in defaults.

Missing config files use defaults.
Invalid user config is reported even if project config would override the
invalid value.

Example:

```toml
[workspace]
default_layout = "simple"

[ui]
show_action_bar = true
mouse = "auto"
unicode = "auto"

[[saved_commands]]
name = "tests"
command = "cargo test"

[[saved_commands]]
name = "server"
command = "npm run dev"
long_running = true

[[menu_entries]]
label = "Run tests"
menu = "Commands"
command = "cargo test"
confirm = false

[[menu_entries]]
label = "Deploy staging"
menu = "Commands"
command = "./deploy staging"
danger = "destructive"
confirm = true

[[saved_prompts]]
name = "Review PR"
text = "Review this diff for correctness, regressions, and missing tests."

[[pane_presets]]
name = "scratch"

[[pane_presets]]
name = "logs"
command = "tail -f app.log"
```

Supported values:

- `mouse`: `auto`, `enabled`, `disabled`,
- `unicode`: `auto`, `enabled`, `ascii`.

`show_action_bar = false` omits the generated helper pane from NoMux built-in
and quick layouts. Function-key bindings and `nomux action help` remain
available.

Unknown keys and invalid values are rejected with the config path in the error.
`nomux doctor` reports whether config loaded successfully and summarizes how
many saved commands, workflow menu entries, saved prompts, and pane presets it
found.

## Saved Commands

Saved commands are ordinary user commands that can be listed, edited, and run in
a new pane:

```bash
nomux command list
nomux command history
nomux command pick
nomux command pick --query test
nomux command pick --run tests --workspace my-workspace
nomux command add tests -- cargo test
nomux command add server --long-running -- npm run dev
nomux command run tests --workspace my-workspace
nomux command remove tests
```

Project config can add commands through `.nomux/config.toml`; project commands
override same-name user commands and append project-only commands.

Saved command text is executable local config. NoMux shows the command before
running it, splits it into argv, and does not implicitly wrap it in `sh -lc`.
Quoted arguments are preserved during argv splitting; shell interpolation is
not performed.
The `long_running` flag is a label for discoverability; it does not change
execution semantics yet.

`command pick` is intentionally generic: it shows saved commands plus a custom
command option, supports fuzzy filtering with `--query`, and does not
special-case any tool or agent brand.

`command history` shows recent saved-command launches as local metadata. It
stores the saved command name, requested workspace, and command text; it does
not store command output, terminal output, environment variables, or secrets.

## Workflow Menu Metadata

`[[menu_entries]]` lets user or project config describe common workflow actions
for the future app-shell `Commands` menu without editing Zellij config:

```toml
[[menu_entries]]
label = "Run tests"
menu = "Commands"
command = "cargo test"
confirm = false

[[menu_entries]]
label = "Deploy staging"
menu = "Commands"
command = "./deploy staging"
danger = "destructive"
confirm = true
```

Destructive entries must set `confirm = true`. NoMux does not guess danger from
the command text, and opening a menu never runs the command.

Saved prompts are text templates, not shell commands:

```toml
[[saved_prompts]]
name = "Review PR"
text = "Review this diff for correctness, regressions, and missing tests."
```

NoMux stores saved prompts as local config metadata. It does not run prompts as shell commands.
When the app-shell plugin is installed, the Commands menu can
load configured commands and saved prompts from the shared menu JSON. Safe
configured commands open in a new command pane, destructive/config-confirmed
commands ask for Enter confirmation, and saved prompts are inserted as text.
Live focus and terminal-specific mouse behavior still need attached-terminal
validation.

For app-shell development and tests, the shared menu model can be exported as
JSON without opening a session:

```bash
nomux action menu --json
nomux action menu --json --plugin-release
```

That output includes built-in menu categories, configured workflow entries, and
saved prompts. The app-shell plugin consumes this model for the Commands menu.
The `--plugin-release` variant still marks unvalidated runtime actions as
hint-only, confirmation-required, prompt-required, or unsupported instead of
over-promising click behavior.

## Palette

`palette` is the broad, keyboard-first discovery surface for users who remember
only `nomux`. It fuzzy-searches core actions, running sessions, saved
commands, configured workflow entries, saved prompts, pane presets, built-in
layouts, and help topics. Rows show the type, label, and exact command or
recovery text.

```bash
nomux palette
nomux palette --query split
nomux palette --query running
nomux palette --run logs --workspace my-workspace
```

`--run` executes matching saved commands, pane presets, safe action rows,
session attach rows, help topics, and layout previews through the same code
paths as their explicit commands. Configured workflow entries and saved prompts
are handled by the app-shell Commands menu when the plugin is installed.

## Pane Presets

Pane presets are saved pane-opening shortcuts. A preset with no command opens a
new shell pane; a preset with `command` opens that command in a new pane using
direct argv execution.

```bash
nomux pane preset list
nomux pane preset run logs --workspace my-workspace
nomux preset list
nomux preset run scratch --workspace my-workspace
```

Project config can add or override presets through `.nomux/config.toml`.

## In-Session Actions

NoMux-created sessions show a compact watched menu strip generated from the
same action model as `nomux action help`. The default strip is deliberately
menu-like even before the optional clickable plugin is enabled: it shows the
main operation groups (`Session`, `Pane`, `Tabs`, `Layout`, `Commands`,
`Help`) and the highest-value actions directly.
`nomux help actions` lists the visible keys beside their CLI fallbacks, so
users can still act when F-keys, Alt keys, SSH, or a nested multiplexer
intercepts a shortcut.

For contextual help:

```bash
nomux help
nomux help actions
nomux help commands
nomux help tabs
nomux help panes
nomux help palette
nomux help terminal
nomux help layouts
nomux help config
```

Default in-session keys:

- `F1`: help panel,
- `F2`: new shell pane,
- `F3`: split right,
- `F4`: split down,
- `F5`: rename pane,
- `F6`: close focused pane; this may terminate the command running there,
- `F7`: focus next pane,
- `F8`: zoom/unzoom focused pane,
- `F9`: layout help panel,
- `Alt+1` / `Alt+2` / `Alt+4`: try side-by-side, stacked, or grid layouts when
  Zellij supports runtime layout override,
- `Alt+Arrow`: focus a pane by direction,
- `F10`: leave the session running.

The same layout attempts are available from the shell. On Zellij versions
without runtime layout override, NoMux prints a clear unsupported-version
message instead of pretending the layout changed:

```bash
nomux action layout 2x1
nomux action layout 1x2
nomux action layout 2x2
nomux action layouts
```

Mouse support is optional. `mouse = "auto"` and `mouse = "enabled"` generate
Zellij `mouse_mode true`; `mouse = "disabled"` generates `mouse_mode false`.
When enabled, Zellij can handle pane focus and pane-border resizing in
terminals that support it. Mouse wheel behavior depends on the terminal,
Zellij mode, and the focused program. Press `F12` to toggle mouse mode for the
current Zellij client when selection or copy gets in the way. If mouse behavior
is inconsistent, `Alt+Arrow` or `F7` changes pane focus without mouse support.
Hold Shift when selecting or copying terminal text, or set `mouse = "disabled"`
when a terminal needs normal selection by default. `nomux doctor` reports the
configured mouse mode, but it cannot detect live per-client mouse capture from a
detached CLI command. Static NoMux fallback labels are not clickable; the
app-shell plugin is the clickable path when its WASM artifact is installed.
Without that artifact, NoMux automatically keeps the compact fallback UI.

When the app-shell plugin is installed, the `Session` menu exposes
`Zellij Sessions...`, `New Session`, `Leave running`, and confirmed
`Kill session` actions. `Zellij Sessions...` launches the native Zellij session
manager; `nomux workspaces` remains available from the CLI as a compatibility
metadata view.

If `Alt+M` types a character into the shell instead of opening the menu,
configure the terminal's Alt/Meta behavior to send Esc-prefixed keys, or use the
mouse/menu labels and CLI fallbacks from `nomux help actions`.

The app-shell top row includes a compact tab indicator when tab data is known.
Click `Tab N/M name` to open `nomux tabs --interactive` in a floating pane.
The status/action row keeps high-frequency controls visible instead of
rendering a full tab list inline.

Copy and scrollback stay with the terminal emulator. If a full-screen pane
program captures keys, use the terminal emulator's copy mode or scrollback, and
check fallback rendering with:

```bash
NO_COLOR=1 nomux doctor
TERM=dumb nomux doctor
nomux action bar --width 40 --ascii
nomux action bar --workspace-name dev --mouse on --width 120
timeout 2s nomux action bar --watch --width 80
```

Use:

```bash
nomux action help
```

Available action commands:

```bash
nomux action new-shell
nomux action run -- <command> [args...]
nomux action split-right
nomux action split-down
nomux action resize increase right
nomux action resize decrease left
nomux action zoom
nomux action focus-next
nomux action focus-previous
nomux action focus left
nomux action rename <label>
nomux action close-pane --yes
```

`action run` passes argv directly to the backend. It does not implicitly wrap
commands in `sh -lc`.

`action resize`, `action zoom`, and `action focus...` use Zellij's current
attached client context, so they must be run from inside an attached NoMux
session.

Leaving is available as the visible `F10` binding in NoMux-created sessions.
It detaches from Zellij while the session keeps running.

## Development

```bash
cargo fmt --check
cargo test
```

For isolated local state during testing:

```bash
NOMUX_HOME=/tmp/nomux-dev cargo run -- sessions
```

Release validation lives outside the landing-page flow:

```bash
scripts/manual/preflight_validation.sh
scripts/manual/release_gate.sh
```

Use `scripts/manual/ssh_validation.md`, `docs/dogfood-matrix.md`, and
`docs/validation-log.md` for human-attached terminal, SSH, nested mux,
copy/scrollback, and F-key evidence before any release-ready claim.
