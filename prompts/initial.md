# NoMux: Initial Product Specification and Build Prompt

## 0. Purpose of This Document

This document is the initial high-level product and engineering prompt for building **NoMux**.

It should guide the first implementation from product vision to MVP architecture. It intentionally describes what we want, why it matters, what to build first, what not to build first, and how the user experience should feel.

The goal is not to create another raw terminal multiplexer. The goal is to create a friendly, discoverable, terminal-native workspace that gives users the power of a multiplexer without requiring them to think like terminal-multiplexer power users.

---

# 1. Product Identity

## Name

**NoMux**

## CLI command

```bash
nomux
```

## Core meaning

NoMux means:

> The power of a terminal multiplexer, without multiplexer pain.

NoMux is not anti-multiplexer. It is anti-friction.

It should hide most of the complexity users associate with `tmux`, `screen`, or even Zellij, while still giving them the practical benefits:

* persistent sessions,
* detach/reconnect,
* panes,
* layouts,
* background processes,
* long-running workflows,
* terminal-native SSH compatibility.

## Possible taglines

* No terminal multiplexer pain.
* A friendly terminal workspace for long-running command sessions.
* Run shells, agents, logs, tests, and servers side by side.
* A discoverable terminal workspace that survives disconnects.
* Keep your terminal workspaces visible, running, and recoverable.

## Important positioning decision

NoMux should **not** feel primarily like an “AI agent launcher.”

AI coding agents are an important use case, but they should be modeled as ordinary commands running inside panes.

The product hierarchy is:

```text
NoMux
└── Workspace
    └── Pane
        └── Command
```

Not:

```text
NoMux
└── AI Agent
    └── Pane
```

This keeps the product more durable, less cringe, and useful beyond the current AI-agent wave.

---

# 2. Product Vision

Modern terminal work increasingly involves many simultaneous processes:

* one or more AI coding agents,
* a shell,
* a dev server,
* logs,
* tests,
* monitoring scripts,
* backtests,
* data jobs,
* SSH sessions,
* long-running maintenance commands,
* git status/diff views,
* local services.

Power users solve this with `tmux`, Zellij, custom scripts, shell aliases, and muscle memory.

Most users do not.

Even many strong developers dislike terminal multiplexers because they feel:

* opaque,
* modal,
* hard to discover,
* easy to get lost in,
* easy to detach from accidentally,
* hard to reconnect to,
* difficult to explain to less terminal-native users.

NoMux should make this workflow obvious.

The user should be able to SSH into a server, run:

```bash
nomux
```

and immediately see:

* what NoMux workspaces are already running,
* which ones are detached,
* which commands/panes are inside when known,
* which one was active recently,
* how to reconnect,
* how to start a new workspace,
* how to create a long-running background workspace.

The core product feeling should be:

> “I can see what is alive, reconnect instantly, and run multiple command panes without learning tmux.”

---

# 3. Primary User

## 3.1 Developer using AI coding tools

The user may run tools like:

* Codex,
* Claude Code,
* OpenCode,
* Aider,
* Gemini CLI,
* Kilo/Cline-like agents,
* custom local scripts,
* shell-based coding assistants.

But NoMux should treat all of these as **commands**, not as top-level product concepts.

## 3.2 Developer working over SSH

This is a core use case.

The user may run NoMux on:

* remote Linux server,
* cloud VM,
* Hetzner box,
* AWS/GCP instance,
* office server,
* local LAN machine,
* development container.

NoMux must work well inside a normal terminal over SSH.

A user should be able to:

```bash
ssh my-server
nomux
```

and easily reconnect to a running workspace.

## 3.3 Researcher / quant / data scientist

The user may run:

* Python scripts,
* backtests,
* data downloaders,
* model training,
* process monitors,
* logs,
* notebooks or notebook servers,
* shell agents,
* monitoring scripts.

They care about:

* long-running process visibility,
* easy reconnection,
* not losing state,
* clear labels,
* low operational friction.

## 3.4 Non-multiplexer user

This user is not stupid. They simply do not want to learn terminal-multiplexer internals.

They want visible options:

* Reconnect,
* New workspace,
* Shell,
* Dev workspace,
* Monitor workspace,
* Custom command,
* Help,
* Detach safely.

NoMux should never make this user feel dumb.

---

# 4. Product Philosophy

## 4.1 Terminal-native, app-like experience

NoMux should feel like a finished application, even though it runs in the terminal.

Bad experience:

```text
Install Zellij.
Copy this KDL config.
Install these plugins.
Edit this config path.
Remember these keybindings.
Run this long backend command.
```

Good experience:

```bash
nomux
```

Then the user sees a clear, friendly session lobby.

## 4.2 Discoverability over memorization

NoMux should prefer visible choices over hidden keybindings.

The user should be able to discover:

* running sessions,
* reconnect action,
* new workspace action,
* layouts,
* command templates,
* help,
* detach,
* split pane,
* switch pane,
* resize pane,
* zoom pane,
* close pane,
* rename pane,
* open new shell,
* start command,
* project selection.

Keybindings can exist, but they should not be the only way to understand the app.

Shortcuts should be accelerators, not the primary product model. If a user remembers no multiplexer shortcuts, they should still be able to operate NoMux through visible actions, contextual help, and a command palette.

NoMux must not steal ordinary typing from shells, editors, REPLs, or full-screen terminal programs. Visible shortcuts should either use a deliberate NoMux control entry point or apply only while a NoMux menu is open.

## 4.3 Sessions first

When the user runs:

```bash
nomux
```

NoMux should first answer:

> “Do I already have something running?”

This is the most important UX principle.

NoMux should not blindly open a new empty workspace if a relevant session already exists.

## 4.4 Commands are one level deeper

The initial screen should not prominently show:

* Codex,
* Claude,
* npm,
* pytest,
* dev server,
* logs.

Those are just commands or command templates.

The first screen should show:

* running workspaces,
* reconnect,
* new workspace,
* project,
* layout,
* help.

Only after the user chooses to create/configure a workspace should NoMux ask which commands to run.

## 4.5 Local-first, cloud-optional

NoMux must be fully useful without an account.

Future commercial features may include:

* encrypted sync,
* desktop app,
* mobile app,
* web dashboard,
* push notifications,
* team workspaces,
* cloud relay,
* hosted metadata,
* managed remote workspaces.

But the local terminal core should remain genuinely useful and open.

## 4.6 Agent-aware, not agent-locked

NoMux can provide convenience presets for common AI coding tools, but it must remain command-agnostic.

Good model:

```text
Saved command: codex
Saved command: claude
Saved command: npm test
Saved command: python monitor.py
Saved command: tail -f logs/app.log
```

Bad model:

```text
NoMux is a Claude/Codex launcher.
```

NoMux should work equally well for:

* coding agents,
* shell commands,
* monitoring scripts,
* tests,
* logs,
* servers,
* arbitrary long-running commands.

## 4.7 GUI strategy

NoMux should not start as a desktop GUI.

The core use case is terminal-native work over local shells and SSH. A desktop GUI cannot be the primary interface for reconnecting to remote terminal workspaces.

But NoMux should absolutely have an app-like terminal UI:

* session lobby,
* visible in-session action bar,
* action menu or command palette,
* contextual help,
* safe confirmation dialogs,
* optional mouse support where reliable.

Desktop, web, and mobile interfaces can be useful later for overview, notifications, and remote management. They should not replace the terminal-native product surface.

## 4.8 Zero-memorization test

The product should pass this test:

> A user who remembers only `nomux` can start or reconnect to a workspace, open a shell, split the screen, close a pane, detach safely, and find help.

If a core operation requires reading docs or remembering a backend keybinding, NoMux has not solved the intended problem yet.

---

# 5. Core Product Promise

NoMux gives users a simple terminal workspace where they can:

* start named workspaces,
* run multiple command panes,
* detach safely,
* keep commands running in the background,
* reconnect from SSH,
* see what sessions are alive,
* resume work without remembering backend mux commands.

A user should be able to do:

```bash
nomux
```

See existing workspaces.

```bash
nomux new
```

Create a new workspace.

```bash
nomux start monitor --detach
```

Start a background monitoring workspace.

```bash
nomux attach monitor
```

Reconnect later.

```bash
nomux sessions
```

List workspaces.

```bash
nomux doctor
```

Check installation and backend health.

---

# 6. High-Level UX

## 6.1 Initial screen when sessions exist

This is the most important screen.

When the user runs:

```bash
nomux
```

and NoMux finds running workspaces, show a session lobby:

```text
NoMux

Running workspaces
────────────────────────────────────────────────────

● my-app
  detached   4 panes   last activity 2 min ago
  path: ~/code/my-app
  branch: feature-auth

  panes:
    shell                 running
    command: review       running
    tests                 exited 0
    server                running

  [Enter] Reconnect


○ research-runner
  detached   6 panes   last activity 11 min ago
  path: ~/research/futures

  panes:
    backtest-grid         running
    logs                  active
    shell                 running

  [2] Reconnect


○ infra-monitor
  detached   3 panes   last activity 38 sec ago

  panes:
    monitor.py            running
    logs                  active
    shell                 running

  [3] Reconnect


[n] New workspace    [p] Projects    [s] Sessions    [?] Help
```

Important details:

* Running workspaces appear first.
* Default action is reconnect to the most relevant/recent workspace.
* The screen avoids vendor/tool noise.
* Pane commands can be summarized generically.
* Exact command details can be shown in details view.
* The mockup shows the ideal state. MVP should omit pane status, exit codes, or last-activity precision when they cannot be verified.

## 6.2 Initial screen when no sessions exist

If no sessions are running:

```text
NoMux

Start workspace
────────────────────────────────────────────────────

Current directory:
  ~/code/my-app

Detected:
  git repo: my-app
  branch: feature-auth

Choose:

[Enter] Default workspace
[s]     Shell only
[d]     Dev workspace
[m]     Monitor workspace
[c]     Custom command
[p]     Choose project
[?]     Help
```

Again, do not show Codex/Claude/npm prominently here.

The initial screen is about workspace shape, not command brands.

## 6.3 Workspace creation flow

This is the target creation experience. MVP may start with a smaller flow if the reconnect loop is not excellent yet.

If user chooses `Dev workspace`:

```text
Dev workspace

What should this workspace include?
────────────────────────────────────────────────────

[x] Shell
[ ] Command pane
[ ] Test command
[ ] Server command
[ ] Log command

[a] Add command
[Enter] Start workspace
[Esc] Back
```

If user chooses `Add command`:

```text
Add command

Choose command type
────────────────────────────────────────────────────

[1] Plain shell command
[2] Saved command
[3] Long-running command
[4] One-shot command
[5] Agent-like command

[c] Custom command
[Esc] Back
```

Only then show detected command templates:

```text
Saved commands

Detected or configured commands
────────────────────────────────────────────────────

[1] codex
[2] claude
[3] opencode
[4] npm test
[5] npm run dev
[6] pytest
[7] tail -f logs/app.log

[c] Custom command
[Esc] Back
```

This keeps the product generic while still making common AI/dev commands convenient.

Do not let this flow turn into v1 scope creep. Saved commands, command taxonomy, and detected templates are useful only after basic workspace create/detach/reconnect is reliable.

## 6.4 Running workspace view

Inside a NoMux workspace:

```text
┌──────────────────────────────┬──────────────────────────────┐
│ shell                        │ command: review              │
│                              │                              │
├──────────────────────────────┼──────────────────────────────┤
│ tests                        │ server                       │
│                              │                              │
└──────────────────────────────┴──────────────────────────────┘

NoMux: my-app  |  [NoMux] actions  [NoMux s] shell  [NoMux v] split  [NoMux d] detach
```

Pane labels matter. Users should know what each pane is.

This bottom bar is not decoration. It is part of the core product.

Users should be able to perform common workspace operations without remembering backend shortcuts:

* open a new shell pane,
* run a command in a new pane,
* split right,
* split down,
* switch panes,
* resize panes,
* zoom/unzoom the active pane,
* rename the active pane,
* close the active pane safely,
* detach the workspace,
* open help.

The exact key labels can change after implementation testing, but the operations must remain discoverable on screen or one obvious action away.

`NoMux` in the mockups means the product's control entry point, not a literal key name. The actual default should be chosen during the interaction spike based on terminal compatibility. Candidate triggers might include a function key, a control chord, or a configurable prefix. The important rule is that NoMux must not capture normal printable characters while the user is typing in a pane.

## 6.4.1 In-session action menu

The main escape from shortcut memorization is an in-session action menu or command palette.

Example:

```text
Actions
────────────────────────────────────────────────────

Pane
  [s] New shell
  [r] Run command
  [→] Split right
  [↓] Split down
  [z] Zoom pane
  [n] Rename pane
  [x] Close pane

Workspace
  [d] Detach
  [l] Change layout
  [k] Kill workspace

Help
  [?] Show help
  [Esc] Back
```

Principles:

* one obvious NoMux control entry point should open the menu,
* `?` should show contextual help while NoMux controls are focused,
* dangerous actions should explain consequences before running,
* shortcuts shown in the menu are menu accelerators, not globally stolen keys,
* the menu should work in a normal SSH terminal,
* the user should not need to know whether Zellij, tmux, or another backend is underneath.

Fuzzy search can come later. The MVP only needs a clear action menu with the essential operations.

## 6.4.2 Modes and focus

NoMux must make it clear whether keyboard input is going to the active pane or to NoMux controls.

Users should not feel trapped in a hidden modal state.

Rules:

* normal typing goes to the active pane,
* NoMux commands require a visible control entry point or an open NoMux menu,
* NoMux must not reserve ordinary letters globally,
* action/menu/help mode should be visually obvious,
* `Esc` should back out of NoMux menus when safe,
* closing a menu should return focus to the active pane,
* pane focus should be visible,
* the active workspace name and active pane label should be visible when space allows.

## 6.4.3 Input compatibility

NoMux must coexist with real terminal programs.

Common pane contents include:

* shells,
* `vim` / `nvim`,
* `less`,
* `htop`,
* REPLs,
* SSH sessions,
* interactive CLIs,
* AI coding tools,
* nested terminal apps.

Requirements:

* printable characters should go to the active pane unless a NoMux menu is open,
* common editor and shell shortcuts should not be casually intercepted,
* the NoMux control entry point should be configurable,
* there should be a visible fallback path when a terminal cannot send the preferred control key,
* nested SSH should remain usable,
* users should be able to discover the control entry point after reconnecting.

## 6.4.4 Pane closing safety

Closing a pane can kill a running process.

NoMux should treat close as a safe, intentional action:

* closing an idle shell can be quick,
* closing a pane with a running foreground command should ask for confirmation if detectable,
* if process state is unknown, say that clearly,
* killing the whole workspace must be harder than closing one pane,
* detach must never be confused with close or kill.

## 6.4.5 Small terminals and mouse support

NoMux must work in small SSH terminals.

When space is limited:

* keep the active pane usable,
* shorten the action bar,
* keep `?` help discoverable,
* move less important controls into the action menu,
* avoid layouts that make panes too small to read.

Mouse support is optional but desirable. If the backend supports it reliably, clicking panes, dragging pane borders, and scrolling pane output should work. Mouse support must not be required.

Mouse support has three levels:

* baseline: keyboard-only operation works everywhere,
* backend-native: click panes to focus, drag borders to resize, and use wheel scrolling when the terminal/backend combination supports it,
* NoMux-clickable: click visible NoMux actions such as New, Split, Help, Layouts, and Leave.

NoMux-clickable controls should not be promised by a static text action bar, because terminal programs only receive mouse events when an interactive TUI/plugin is running and mouse mode is enabled. A future NoMux Zellij plugin may add clickable action chips, but the keyboard path must remain equally visible and complete.

F12 should toggle mouse mode where the backend supports it. Help must explain the copy tradeoff clearly: when mouse mode is enabled, terminal selection may require Shift-drag or disabling mouse mode, depending on terminal behavior.

## 6.4.6 Accessibility and terminal fallback

The UI should not depend on color, Unicode, or mouse input.

Rules:

* color may reinforce state but must not be the only signal,
* status words such as `detached`, `attached`, `stale`, and `unknown` should remain visible,
* ASCII fallback should exist for box drawing and icons,
* high-contrast terminals should remain readable,
* keyboard-only operation is mandatory,
* help text should use plain language before shortcut tables.

## 6.4.7 Existing mux and nested sessions

Users may run NoMux inside `tmux`, Zellij, SSH, or another NoMux workspace.

Nested multiplexers are a common source of confusion.

MVP behavior:

* detect common parent mux environments when possible,
* warn if the chosen NoMux control entry may conflict,
* avoid requiring nested backend shortcuts,
* explain whether NoMux is managing a new backend session or attaching to an existing NoMux workspace,
* do not attempt complex nested-session management in MVP.

## 6.5 Reconnection from SSH

User starts work:

```bash
nomux start monitor --detach
```

NoMux responds:

```text
Started NoMux workspace: monitor

Running in background:
  monitor.py
  tail -f logs/app.log
  shell

Reconnect:
  nomux attach monitor
```

Later:

```bash
ssh my-server
nomux
```

NoMux shows:

```text
NoMux found 1 running workspace.

● monitor
  detached   3 panes   last activity 38 sec ago

[Enter] Reconnect
[n]     New workspace
[?]     Help
```

This is a central product feature.

---

# 7. Reconnection Model

NoMux should support persistent background sessions by using an existing terminal multiplexer backend.

The user should not need to know backend commands.

## 7.1 Session lifecycle

Create:

```bash
nomux new
```

Detach:

```text
[d] detach
```

Start detached:

```bash
nomux start monitor --detach
```

List:

```bash
nomux sessions
```

Reconnect:

```bash
nomux
```

or:

```bash
nomux attach monitor
```

Kill intentionally:

```bash
nomux kill monitor
```

Kill must be explicit and conservative.

`nomux kill <workspace>` means stop the backend session and all processes inside it. Before doing this interactively, NoMux should show the workspace name, project path if known, and a short warning that running commands will be terminated.

For scripts and automation, provide a non-interactive confirmation flag later:

```bash
nomux kill monitor --yes
```

Do not silently map "quit lobby" or "detach" to "kill workspace."

## 7.2 Default behavior of `nomux`

`nomux` should be context-aware.

| Situation                              | Behavior                           |
| -------------------------------------- | ---------------------------------- |
| No running sessions                    | Show start screen                  |
| One running session in current project | Show reconnect option as default   |
| Multiple running sessions              | Show session lobby                 |
| Detached background session exists     | Show it prominently                |
| User passes `--new`                    | Force new workspace                |
| User passes `attach <name>`            | Attach directly                    |
| Backend metadata stale                 | Show stale state and offer cleanup |

## 7.2.1 Workspace identity and matching

NoMux must define how it decides that a running workspace is "relevant."

MVP identity rules:

* each workspace has a stable NoMux id,
* display names are user-facing and may collide only if NoMux disambiguates them,
* backend session names are generated from the NoMux id, not from display text alone,
* current-project matching uses canonical project path where possible,
* git branch may help display context but must not be the only identity key,
* duplicate names should be rejected or suffixed before workspace creation.

Avoid accidental duplicate sessions. If the user runs `nomux` in a project that already has a detached workspace, reconnect should be easier than creating another workspace.

## 7.3 Attached elsewhere

If a workspace is already attached in another terminal, NoMux should show that clearly:

```text
● my-app
  attached elsewhere   last activity now

[Enter] Attach too
[n]     New workspace
[v]     Details
```

Read-only attach can be a later feature. The important thing is visibility.

MVP behavior should be simple:

* detect attached-elsewhere if the backend exposes it,
* warn before attaching to an already attached workspace,
* allow attach if the backend safely supports it,
* do not promise read-only mode,
* do not promise collaborative semantics,
* do not claim who or what is attached unless known.

---

# 8. Implementation Strategy

## Recommendation

Build NoMux as:

> A Rust CLI/product distribution that uses Zellij as its first backend, generates NoMux-specific layouts/configs, owns a NoMux session metadata registry, and later adds optional NoMux Zellij plugins.

Do not build a multiplexer from scratch.

Do not fork Zellij initially.

Do not start with a desktop GUI.

Do not make the first version depend on cloud sync.

## 8.1 Architecture

```text
NoMux
├── nomux CLI
├── session lobby TUI
├── in-session action UI
├── NoMux metadata registry
├── generated layouts
├── generated backend config
├── managed or located Zellij binary
├── backend adapter
│   └── zellij adapter first
├── optional plugin layer later
│   └── NoMux bar / command palette
└── optional local daemon later
```

## 8.2 Why not from scratch

Building a terminal multiplexer from scratch means owning:

* PTY handling,
* terminal rendering,
* scrollback,
* resizing,
* pane splitting,
* sessions,
* detach/reattach,
* input routing,
* copy mode,
* terminal compatibility,
* SSH quirks,
* crash recovery.

That is not the product.

The product is:

* session visibility,
* reconnect UX,
* simple background workspaces,
* good defaults,
* command panes,
* easy layouts,
* one-command install,
* friendly interaction model.

Use a mature mux for terminal mechanics.

## 8.3 Why Zellij first

Zellij is a good first backend because it has:

* sessions,
* detach/reattach,
* layouts,
* panes,
* command panes,
* background sessions,
* plugins,
* a more discoverable default UX than tmux,
* a path toward in-session UI plugins.

tmux can be a later backend if needed, but Zellij should be the first substrate.

This choice must be proven, not assumed. Phase 0 must answer whether NoMux can reliably create sessions, attach to them, start detached workspaces, load layouts, identify attached/detached state, and recover from stale metadata using Zellij without fragile hacks.

If Zellij cannot expose enough state for the promised lobby experience, NoMux should narrow the v1 promise rather than invent false precision. The lobby may show only facts it can verify:

* backend session exists,
* NoMux metadata exists,
* project path from metadata,
* layout from metadata,
* attached/detached state if the backend reports it,
* pane count and command labels only when reliably known.

Do not fake pane health, command exit codes, activity timestamps, or "thinking" status.

## 8.4 NoMux owns the product experience

Zellij owns terminal mechanics.

NoMux owns:

* CLI,
* install/update,
* session lobby,
* in-session action bar / action menu,
* project detection,
* metadata,
* layout selection,
* command templates,
* labels,
* background workspace creation,
* reconnect behavior,
* friendly help,
* optional future sync.

## 8.5 Differentiation requirement

NoMux must avoid becoming "Zellij with a config."

The differentiated product layer is:

* a session lobby that answers "what is already running?",
* project-aware reconnect defaults,
* named workspaces with human metadata,
* safe creation that avoids accidental duplicates,
* detached background workspace creation,
* stale-state detection and cleanup,
* simple installation and health checks,
* discoverable in-session pane operations,
* clear command labels and workspace summaries.

If an early build does not deliver at least the lobby, reconnect defaults, metadata, detached start, minimal in-session actions, and `doctor`, it should be described as a technical spike rather than an MVP.

---

# 9. NoMux Components

## 9.1 CLI

The CLI is the main product surface.

MVP commands:

```bash
nomux
nomux new
nomux attach
nomux attach <workspace>
nomux sessions
nomux start <template> --detach
nomux kill <workspace>
nomux doctor
nomux version
```

Near-term commands:

```bash
nomux config
nomux config open
nomux config reset
```

Later commands:

```bash
nomux command add
nomux command list
nomux project list
nomux project open
nomux layout list
nomux layout edit
nomux update
nomux uninstall
```

CLI behavior rules:

* In an interactive TTY, `nomux` may show the lobby TUI.
* In a non-interactive environment, commands must not hang waiting for keypresses.
* Machine-readable output can come later, but exit codes should be meaningful from v1.
* Errors should name the failed operation and the likely fix.
* The CLI must never require users to run raw Zellij commands for normal workflows.

## 9.2 Session lobby

The session lobby is the first major differentiator.

It should be implemented outside Zellij first, likely as a small Rust TUI.

Reason:

* it appears before attaching to a workspace,
* it can inspect all sessions,
* it can decide whether to attach or create,
* it keeps NoMux branded and user-friendly.

Possible stack:

```text
Rust
clap
ratatui
crossterm
serde
toml
json
```

## 9.3 Metadata registry

Zellij knows that sessions exist.

NoMux knows what they mean.

NoMux should store friendly session metadata.

Example location:

```text
~/.local/share/nomux/sessions/
```

Example session metadata:

```json
{
  "id": "my-app-feature-auth",
  "display_name": "my-app",
  "backend": "zellij",
  "backend_session": "nomux-my-app-feature-auth",
  "project_path": "/home/os/code/my-app",
  "branch": "feature-auth",
  "layout": "dev",
  "created_at": "2026-06-01T10:12:00Z",
  "last_seen": "2026-06-01T12:44:00Z",
  "status": "detached",
  "panes": [
    {
      "id": "pane-shell",
      "label": "shell",
      "type": "shell",
      "command": null,
      "status": "running"
    },
    {
      "id": "pane-review",
      "label": "command: review",
      "type": "command",
      "command": "codex",
      "status": "running"
    },
    {
      "id": "pane-tests",
      "label": "tests",
      "type": "command",
      "command": "pytest",
      "status": "exited",
      "exit_code": 0
    }
  ]
}
```

This metadata can be approximate in v1, but the approximation must be explicit.

Backend liveness is the source of truth. Metadata gives human meaning.

Truth model:

* If the backend session exists and metadata exists, show the workspace normally.
* If the backend session exists but metadata is missing, show it as an unmanaged backend session and offer import/adopt later.
* If metadata exists but the backend session is gone, show it as stale and offer cleanup.
* If the project path is missing, show the saved path and mark it unavailable.
* If the git branch changed or cannot be read, omit the branch or mark it unknown.
* If pane status cannot be verified, show labels and commands but not fake health.

Hard cases that must be handled deliberately:

* duplicate workspace names,
* deleted project directories,
* backend crashes,
* stale metadata files,
* attached sessions in another terminal,
* command panes that exit before metadata updates,
* NoMux version upgrades that change metadata shape.

Use a metadata schema version from the start.

## 9.4 Config

NoMux config should be simple and user-owned.

Example location:

```text
~/.config/nomux/config.toml
```

Example:

```toml
[workspace]
default_layout = "default"
show_help_bar = true
resume_last_session = false

[ui]
control_entry = "auto"
show_action_bar = true
mouse = "auto"
unicode = "auto"

[commands]
editor = "nvim"
shell = "$SHELL"

[project]
test_command = "pytest"
server_command = "npm run dev"
logs_command = "tail -f logs/dev.log"

[[saved_commands]]
name = "review"
command = "codex"

[[saved_commands]]
name = "assistant"
command = "claude"

[[saved_commands]]
name = "monitor"
command = "python monitor.py"
long_running = true
```

Use simple TOML. Avoid complex generated config for users.

Config precedence should be explicit:

1. CLI flags,
2. project config,
3. user config,
4. built-in defaults.

Project config can be added after MVP, but the model should be designed now so saved commands and layouts do not need to be reworked later.

Command config must be treated as executable user input. NoMux should show command text before running saved commands created by detection/import, and it should avoid shell interpolation unless the user explicitly asks for shell execution.

UI config should support escape hatches without making first-run setup complex:

* `control_entry = "auto"` should choose a sensible default,
* users should be able to override the control entry if their terminal conflicts,
* `mouse = "auto"` should enable mouse only when reliable,
* `unicode = "auto"` should fall back to ASCII borders/icons when needed,
* `show_action_bar = false` may exist for power users, but visible actions should be on by default.

## 9.5 Layouts

NoMux should ship a few human layouts.

Good initial layouts:

* `simple`
* `default`
* `dev`
* `monitor`
* `grid`
* `multi-command`

Avoid overly AI-specific layout names.

Bad:

* `claude-codex-super-agent-grid`
* `ai-swarm`
* `agentic-dev-flow`

Good:

* `dev`
* `monitor`
* `commands`
* `grid`

Example layouts:

### Simple

```text
┌──────────────────────────────┐
│ shell                        │
└──────────────────────────────┘
```

### Default

```text
┌──────────────────────────────┬──────────────────────────────┐
│ shell                        │ command                      │
└──────────────────────────────┴──────────────────────────────┘
```

### Dev

```text
┌──────────────────────────────┬──────────────────────────────┐
│ shell                        │ command                      │
├──────────────────────────────┼──────────────────────────────┤
│ tests                        │ server/logs                  │
└──────────────────────────────┴──────────────────────────────┘
```

### Monitor

```text
┌──────────────────────────────┬──────────────────────────────┐
│ monitor                      │ logs                         │
├──────────────────────────────┴──────────────────────────────┤
│ shell                                                       │
└─────────────────────────────────────────────────────────────┘
```

## 9.6 Backend adapter

Design backend access behind an interface.

First backend:

```text
Zellij
```

Later possible backend:

```text
tmux
```

Abstract operations:

```text
list_sessions()
create_session(name, layout, detached)
attach_session(name)
kill_session(name)
session_exists(name)
run_command_in_pane(session, pane, command)
split_pane(session, direction)
close_pane(session, pane)
rename_pane(session, pane, label)
focus_pane(session, pane)
resize_pane(session, pane, direction)
toggle_zoom(session, pane)
```

Do not over-abstract too early. Keep it pragmatic.

The adapter does not need every operation before the first spike. It does need to prove that the chosen backend can support the visible in-session actions NoMux promises. If pane operations require a plugin, that plugin belongs in the feasibility spike rather than being postponed until late product polish.

## 9.7 Doctor and diagnostics

`nomux doctor` is part of the core trust story, not a nice-to-have.

It should check:

* NoMux version,
* selected backend and backend version,
* whether Zellij is available and executable,
* metadata directory readability/writability,
* config file parse status,
* whether stale metadata exists,
* whether the terminal appears interactive enough for the lobby,
* whether the configured control entry is usable or needs fallback,
* whether NoMux appears to be running inside another multiplexer,
* whether Unicode and color output appear safe,
* install/update source if known.

It should prefer actionable output over raw dumps:

```text
Zellij: found /usr/bin/zellij, version x.y.z
Metadata: ok
Config: ok
Stale sessions: 1 found, run `nomux sessions --stale`
```

---

# 10. Initial Screen Design Rules

## Rule 1: Running sessions first

If sessions exist, show them before anything else.

## Rule 2: Reconnect is the default action

If there is one obvious session, Enter should reconnect.

## Rule 3: No vendor/tool names on the top level

Do not show Codex, Claude, npm, pytest, etc. prominently on the first screen.

Those appear in:

* details,
* command picker,
* saved command list,
* pane metadata.

## Rule 4: Make detached state obvious

Use clear words:

```text
detached
attached elsewhere
running
exited
stale
unknown
```

## Rule 5: Avoid false precision

If NoMux only knows “last activity from metadata,” say that.

Do not claim an agent is “thinking” unless truly known.

## Rule 6: Make safe actions visible

Always show:

```text
[Enter] Reconnect
[n] New workspace
[?] Help
```

where relevant.

---

# 11. In-Session Design Rules

## Rule 1: Visible operations first

Inside a workspace, the user should always be able to discover how to:

* open a shell,
* split the current pane,
* close the current pane,
* detach,
* get help.

These operations should be visible directly in the action bar or one obvious action away.

## Rule 2: Help is contextual

Help should explain what the user can do from the current place:

* in the lobby, `?` can show session actions because NoMux owns the screen,
* in a workspace, help should be available through the NoMux control entry point,
* in a confirmation dialog, explain the consequence and how to cancel.

Help should not start with backend keybinding tables.

## Rule 3: First-run hints are allowed, but must be calm

On the first workspace attach or creation, NoMux may show a small hint:

```text
Tip: Press NoMux for actions. Use NoMux d to detach safely.
```

Do not show a long tutorial before the user can work.

## Rule 4: Destructive actions explain consequences

Close pane and kill workspace must be visibly different.

Copy should say what will happen:

```text
Close pane "server"?
This may terminate the command running inside it.

[Enter] Close pane    [Esc] Cancel
```

## Rule 5: Copy and scrollback are not ignored

Terminal multiplexer users often get stuck on copy mode and scrollback.

MVP can defer a custom copy/scrollback experience, but it must make the fallback clear:

* document whether normal terminal scrollback works,
* document whether backend copy mode exists,
* include copy/scrollback in later usability testing,
* do not hide backend copy behavior if NoMux cannot simplify it yet.

---

# 12. Background Workspace UX

A user should be able to start a long-running workspace without entering it.

Example:

```bash
nomux start monitor --detach
```

NoMux should show:

```text
Started NoMux workspace: monitor

Running in background:
  monitor
  logs
  shell

Reconnect:
  nomux attach monitor
```

Alternative:

```bash
nomux new --layout monitor --detach
```

When running `nomux` later, this session must be visible.

This is a core MVP requirement.

---

# 13. MVP Scope

MVP means the smallest product that proves NoMux is useful as a friendly reconnectable workspace manager.

Do not include every convenient command or polished flow in the first MVP. If a feature does not help a user see, create, detach, reconnect to, or safely clean up a workspace, it belongs after MVP.

## 13.1 MVP must include

### CLI

```bash
nomux
nomux new
nomux attach
nomux sessions
nomux start <template> --detach
nomux kill <workspace>
nomux doctor
nomux version
```

### Session lobby

* list running NoMux workspaces,
* show detached/attached status,
* show project path if known,
* show layout,
* show pane count if reliably known,
* show recent activity timestamp only if reliably known,
* default reconnect action.

### In-session discoverability

* visible action bar or equivalent always-one-step-away controls,
* contextual help from inside a workspace,
* action menu for common pane/workspace operations,
* clear active pane label or focus indicator when space allows,
* no requirement to remember backend shortcuts for core operations,
* NoMux control entry point that does not steal normal typing,
* compatibility with common full-screen terminal apps inside panes.

### Workspace creation

* create new named workspace,
* create at least one reliable default layout,
* create detached workspace,
* attach to workspace.

### Zellij backend

* vendor or locate Zellij,
* use Zellij sessions,
* use Zellij layouts,
* create detached sessions,
* attach/reconnect reliably.

### Metadata

* store session metadata,
* clean stale sessions,
* show friendly names,
* include metadata schema version.

### Basic command panes

* shell pane,
* custom command pane,
* one predefined detached template such as `monitor`.

### Core pane operations

* open new shell pane,
* run command in new pane,
* split right or down,
* switch panes,
* close active pane with safe confirmation when needed,
* rename active pane,
* detach workspace from visible UI.

### Help

There must be obvious help.

```text
Enter = default action
n = new workspace
q = quit/close where safe
NoMux = open actions inside workspace
NoMux ? = help inside workspace
```

Single-letter actions such as `s` for shell or `x` for close are menu accelerators after the user has entered NoMux controls. They are not global shortcuts while typing in a pane.

## 13.2 MVP should include

* project detection,
* git branch display,
* recent workspaces,
* basic config file,
* basic layout selection,
* custom saved commands,
* safe cleanup for stale metadata beyond the basic stale-session path,
* zoom pane,
* resize pane,
* mouse support where reliable,
* fuzzy command palette.

## 13.3 MVP should not include

* full desktop GUI,
* mobile app,
* cloud sync,
* billing,
* team features,
* complex plugin marketplace,
* custom terminal emulator,
* custom multiplexer,
* heavy local daemon,
* deep AI-agent status inference,
* forced agent-specific workflow,
* multiple backend support,
* read-only attach,
* collaboration/shared-session semantics,
* rich command taxonomy beyond shell/custom/template,
* desktop/web GUI as a primary surface.

---

# 14. Phase Plan

## Phase 0: Feasibility spikes

Goal: prove the product can be built on the chosen substrate before polishing UI or broadening scope.

Phase 0 has three tracks. They can run in parallel, but all must pass before calling anything an MVP.

### Phase 0A: Backend and session spike

Build rough CLI commands:

```bash
nomux new --layout simple
nomux sessions
nomux attach <name>
nomux start monitor --detach
```

Use Zellij directly.

Prove:

* session starts,
* layout loads,
* detached session keeps running,
* reconnect works after terminal close,
* reconnect works over SSH,
* metadata can be associated with backend session,
* attached/detached state can be detected or honestly marked unknown,
* pane count and command labels can be obtained or omitted without breaking the UX,
* stale metadata can be detected when the backend session is gone,
* duplicate workspace names can be rejected or disambiguated.

### Phase 0B: In-session interaction spike

Build the smallest possible in-session control mechanism needed to test pane operations. If that requires a Zellij plugin or generated layout binding, include it in the spike.

Prove:

* a user can open a new shell pane from a visible NoMux action,
* a user can split the active pane from a visible NoMux action,
* a user can close the active pane safely,
* a user can rename the active pane,
* a user can detach without knowing a backend shortcut,
* help is available inside the workspace,
* the NoMux control entry point does not steal normal typing,
* full-screen terminal apps such as `nvim`, `less`, and `htop` remain usable,
* the control entry point works over a normal SSH terminal or has a visible fallback,
* ASCII/no-color fallback remains understandable,
* running inside common parent mux environments is detected or at least not made worse.

### Phase 0C: Install and backend ownership spike

Prove:

* NoMux can locate or provide a compatible Zellij binary,
* `nomux doctor` can explain backend availability and common failures,
* `nomux doctor` can diagnose control-entry and terminal capability problems,
* release packaging has a clear story for Linux and macOS,
* managed backend files and user-owned files are separated,
* uninstall behavior can be explained without surprises.

No fancy UI yet. The spike can be visually rough, but it must prove whether NoMux can own the basic in-session interaction model.

Phase 0 has a pass/fail gate.

Pass if:

* a detached workspace can be started and later reattached,
* `nomux` can show at least name, backend status, project path, and default reconnect,
* a workspace exposes visible actions for new shell, split, close, detach, and help,
* the NoMux control entry point does not interfere with ordinary shell/editor input,
* `nomux doctor` can explain whether Zellij is available and usable,
* terminal/control-entry fallbacks are understandable,
* stale metadata cleanup is safe and understandable.

Fail or narrow scope if:

* Zellij state cannot be queried reliably enough for the lobby,
* Zellij cannot support visible pane actions without brittle hacks,
* NoMux controls conflict with ordinary terminal programs,
* the control entry cannot be made discoverable and reliable,
* layout generation is too fragile across supported platforms,
* vendoring Zellij creates unacceptable install/update complexity,
* detached start or reconnect fails in common SSH usage.

If Phase 0 fails, do not paper over the gaps with UI copy. Either reduce the v1 claims or reconsider the backend strategy.

## Phase 1: Real MVP

Goal: usable by early adopters.

Build:

* Rust CLI,
* session lobby,
* minimal in-session action bar or action menu,
* Zellij backend adapter,
* metadata registry,
* one reliable default layout,
* background workspace creation,
* attach/reconnect,
* new shell, split, close pane, rename pane, detach, and help from visible UI,
* `doctor`.

At this stage, the app should already feel useful.

Phase 1 quality bar:

* a new user can create a workspace and discover core actions without reading docs,
* a new user can recover after forgetting the control entry by seeing the action bar or help,
* reconnect is the default path when relevant sessions exist,
* pane operations do not require backend shortcut knowledge,
* destructive actions are confirmed,
* small terminals remain usable,
* normal pane typing remains reliable,
* ASCII/no-color fallback is usable.

## Phase 1.5: Dogfood and usability hardening

Goal: make the MVP trustworthy before adding feature breadth.

Do:

* run the validation matrix on Linux, macOS, local terminals, and SSH,
* test with shells, `nvim`, `less`, `htop`, REPLs, and AI CLIs inside panes,
* refine the NoMux control entry point based on real terminal behavior,
* fix duplicate-session, stale-metadata, and close/detach confusion,
* test nested `tmux`/Zellij/SSH cases,
* test color-disabled and Unicode-poor terminals,
* polish copy for confirmations, help, and error states,
* document copy/scrollback behavior honestly.

Do not add major new layouts, command-template systems, daemon behavior, or cloud features in this phase.

## Phase 2: Better pane operations, layouts, and command templates

Goal: make real work smooth.

Add:

* resize pane,
* zoom/unzoom pane,
* clearer pane switching UI,
* close-pane process detection where feasible,
* simple/default/dev/monitor layouts,
* saved commands,
* project-level commands,
* command picker,
* test/server/log templates,
* custom command flow,
* long-running command flag,
* per-project config.

AI tools can be configured as saved commands, but not promoted to top-level product identity.

## Phase 3: In-session NoMux UI

Goal: richer app feel inside workspace.

Expand the minimal Phase 1 in-session UI into a stronger control layer:

* fuzzy command palette,
* backend-native mouse support for pane focus, border resize, and scroll,
* mouse-clickable NoMux action bar where supported by an interactive plugin,
* richer session info,
* layout switching previews,
* command history,
* saved pane presets,
* better help pages,
* optional NoMux Zellij plugin if not already required.

MVP should not depend on complex plugin behavior, but it may depend on a small plugin if that is the only clean way to deliver discoverable in-session controls.

## Phase 4: Local daemon, only if needed

Possible uses:

* better process status,
* activity tracking,
* notifications,
* local web UI,
* remote/mobile bridge,
* sync preparation.

Avoid daemon until there is a concrete need.

## Phase 5: Optional commercial layer

Potential future features:

* encrypted sync,
* cross-device metadata,
* mobile companion,
* desktop GUI,
* web dashboard,
* push notifications,
* team workspaces,
* shared templates,
* managed remote sessions.

The free local core must remain good.

## Validation matrix

Every release candidate should be tested against a small matrix before claiming it works.

Core scenarios:

* fresh install, no existing sessions,
* create workspace, detach, reconnect,
* create workspace and discover help without prior knowledge,
* open a new shell pane from visible UI,
* split a pane from visible UI,
* close an idle pane,
* attempt to close a pane with a running foreground command,
* rename a pane,
* detach from visible UI,
* type normal shell text without triggering NoMux actions,
* use `nvim`, `less`, `htop`, a REPL, and an AI CLI inside panes,
* run inside an existing `tmux` or Zellij session,
* run with color disabled,
* run with ASCII fallback,
* use a terminal where the preferred control entry is unavailable,
* start detached workspace, close terminal, reconnect,
* SSH reconnect after disconnect,
* duplicate workspace name attempt,
* stale metadata after backend session is killed externally,
* missing project directory,
* attached elsewhere,
* invalid config file,
* missing backend binary,
* small terminal size,
* copy/scrollback fallback documented and usable,
* non-interactive command invocation.

The expected behavior should be visible in tests or manual QA notes. A narrower v1 is acceptable; an untested broad v1 is not.

## Phase advancement rules

Do not advance phases by calendar time or feature count.

Advance only when the previous phase's risks are resolved or intentionally narrowed in the spec.

Rules:

* Phase 1 cannot start until Phase 0 proves both reconnect and in-session action feasibility.
* Phase 1.5 cannot start until Phase 1 has a usable end-to-end MVP.
* Phase 2 cannot start while basic attach/split/close/detach remains confusing.
* Phase 3 cannot start until the minimal in-session UI has been validated with real users or dogfooding.
* Phase 4 daemon work requires a concrete need that cannot be solved with local metadata and backend queries.
* Phase 5 commercial work must not weaken the free local core.

---

# 15. Security and Trust

NoMux controls terminal processes and may run inside sensitive project directories.

Trust is mandatory.

## 15.1 Open-source local core

The core should be open-source:

* CLI,
* installer,
* layouts,
* configs,
* plugins,
* backend integration.

## 15.2 No telemetry by default

Default: no telemetry.

If telemetry ever exists:

* opt-in,
* explicit,
* inspectable,
* no terminal output,
* no commands,
* no project contents,
* no secrets.

## 15.3 No cloud account required

The local product must work without login.

## 15.4 Credential handling

NoMux should not store AI/API credentials.

Let each command/tool handle its own auth.

## 15.5 Command execution safety

NoMux starts user commands, so command execution must be predictable.

Rules:

* do not auto-run detected commands without user confirmation,
* show the command before saving or launching it,
* distinguish direct executable invocation from shell invocation,
* avoid hidden shell wrapping unless required,
* preserve the user's environment unless a config explicitly overrides it,
* do not capture or upload terminal output,
* do not store command output in metadata.

Pane labels may be stored. Full command strings may be stored only because the user configured or launched them; treat them as sensitive local data.

## 15.6 Metadata privacy

Metadata can reveal project names, paths, branches, commands, and work habits.

Rules:

* store metadata locally by default,
* use user-owned config/data directories,
* keep file permissions private where the platform supports it,
* avoid storing terminal output, secrets, environment variables, or command results,
* make cleanup obvious through `nomux sessions` or `nomux doctor`,
* document exactly what metadata is stored.

## 15.7 Installer safety

Installer should:

* show what it installs,
* verify checksums,
* use pinned versions,
* avoid modifying shell startup files without consent,
* support uninstall,
* support `nomux doctor`.

## 15.8 Recovery and troubleshooting

NoMux should assume terminals, SSH connections, and backend processes sometimes fail.

Rules:

* losing the NoMux frontend should not kill backend sessions,
* stale metadata cleanup should be explicit and reversible where practical,
* recovery commands should be easy to find through `nomux doctor` and `nomux sessions`,
* local diagnostic logs may exist, but they must not include terminal output or secrets,
* crash reports must be opt-in if ever implemented,
* after an update, old metadata should either migrate safely or be marked with a clear explanation.

---

# 16. Packaging

NoMux should be distributed as serious developer tooling.

Initial supported environments should be explicit.

Recommended v1 target:

* Linux and macOS terminals,
* local shells and SSH sessions,
* x86_64 and arm64 where backend binaries are available,
* no Windows-native support until terminal/backend behavior is tested.

Windows through WSL can be treated as Linux if the backend works there.

Initial channels:

* GitHub Releases,
* install script,
* Homebrew tap,
* manual tarballs.

Example:

```bash
curl -fsSL https://get.nomux.dev | sh
```

or:

```bash
brew install nomux
```

Later:

* Nix,
* AUR,
* `.deb`,
* `.rpm`.

The app should manage or vendor the backend where appropriate, so the user does not need to manually install and configure Zellij.

However, vendoring is a product decision with operational cost.

Before committing to vendored Zellij, prove:

* which platforms and CPU architectures are supported,
* how Zellij versions are pinned,
* how checksums are verified,
* how updates happen,
* where the backend binary is installed,
* how NoMux behaves if another Zellij is already on `PATH`,
* how users can inspect, replace, or disable the managed backend,
* how uninstall removes NoMux-owned files without touching user-owned Zellij config.

Acceptable MVP packaging options:

* use an existing `zellij` on `PATH` and explain requirements in `doctor`,
* download a pinned Zellij release during install,
* ship a bundled backend in release tarballs.

Do not make users edit Zellij config manually for the normal path.

Packaging should also define ownership:

* which files are NoMux-owned,
* which files are user-owned,
* which files are backend-owned,
* what uninstall removes,
* what uninstall intentionally leaves behind.

---

# 17. Docs and README Direction

README should start with:

```md
# NoMux

No terminal multiplexer pain.

NoMux is a friendly terminal workspace for running shells, commands, logs, tests, servers, and AI coding tools side by side.

It keeps workspaces running in the background and makes them easy to reconnect to, especially over SSH.
```

Then show:

```bash
nomux
```

and both:

* a session lobby screenshot/mockup,
* an in-session workspace screenshot/mockup with visible actions.

Docs should emphasize:

1. install,
2. first workspace,
3. reconnect after SSH disconnect,
4. opening, splitting, closing, and renaming panes,
5. detaching safely,
6. background sessions,
7. custom commands,
8. layouts,
9. copy/scrollback behavior,
10. config,
11. security,
12. advanced backend details.

Do not start docs by explaining Zellij.

---

# 18. Copy and Tone

NoMux should sound simple, calm, and useful.

Good copy:

```text
NoMux found 2 running workspaces.
Press Enter to reconnect to my-app.
```

Good copy:

```text
Started monitor in the background.
Reconnect with: nomux attach monitor
```

Bad copy:

```text
Supercharge your agentic AI-native terminal productivity.
```

Bad copy:

```text
Welcome to the next-generation hypermultiplexer.
```

The tone should be:

* friendly,
* precise,
* minimal,
* trustworthy,
* not hype-heavy,
* not too nerdy.

---

# 19. Important Product Decisions Already Made

## 19.1 Name

Use **NoMux**.

## 19.2 Initial screen

Initial screen should be a **session lobby** when sessions exist.

## 19.3 First question

The first question is:

> “What is already running?”

Not:

> “Which AI agent do you want?”

## 19.4 Commands

Codex, Claude, npm, pytest, logs, dev servers, etc. are commands.

They belong in command templates or pane details, not top-level initial screen.

## 19.5 Backend

Use Zellij as the first substrate.

NoMux owns UX, state, distribution, and product framing.

## 19.6 No scratch mux

Do not build a multiplexer from scratch.

## 19.7 No fork first

Do not fork Zellij initially.

## 19.8 No cloud-first

No account required for local use.

## 19.9 No desktop-GUI-first

Terminal-native first. Desktop/mobile/web can come later.

## 19.10 In-session discoverability

Visible in-session operations are part of the core product, not late polish.

---

# 20. Success Criteria

NoMux MVP is successful if users say:

* “I installed it easily.”
* “I ran `nomux` and saw what was already running.”
* “I reconnected to my server session instantly.”
* “I started a long-running background workspace.”
* “I did not need to learn tmux.”
* “I opened and split panes without remembering mux shortcuts.”
* “I closed or detached safely without worrying I killed the wrong thing.”
* “I could run arbitrary commands.”
* “AI tools worked naturally as commands.”
* “I understood what each pane was doing.”
* “I trusted what the tool was doing.”

NoMux MVP fails if users say:

* “It is just Zellij with a config.”
* “I got lost.”
* “I did not know how to reconnect.”
* “I had to search docs for how to split or close panes.”
* “I could not tell whether I was typing into a pane or controlling NoMux.”
* “I accidentally created duplicate sessions.”
* “I lost a running command.”
* “I had to learn Zellij first.”
* “It felt like a hardcoded Claude/Codex launcher.”
* “The installer felt unsafe.”
* “It required cloud login for basic use.”

## 20.1 Critical risks to watch

The main product risk is not that the positioning is unclear. The positioning is clear.

The main risk is that implementation cannot reliably support the friendly state NoMux wants to show.

Watch these risks closely:

* NoMux cannot query enough Zellij state for the lobby.
* Metadata drifts from backend reality and users stop trusting it.
* The installer feels less safe than installing Zellij directly.
* The app creates duplicate sessions when the user expected reconnect.
* Pane labels/statuses imply more knowledge than NoMux actually has.
* In-session actions are delayed until later and the product remains a launcher rather than an easier multiplexer.
* Users still need backend shortcut knowledge for ordinary pane operations.
* The first version ships too many layouts and command concepts before the reconnect loop is excellent.
* Users perceive the project as a thin wrapper because the lobby, metadata, and detached-start flow are weak.

The first MVP should bias toward fewer claims and higher trust.

---

# 21. Final Product Definition

NoMux is an open-source, terminal-native workspace manager that makes long-running terminal sessions visible, reconnectable, and easy to use.

It uses a mature multiplexer backend for terminal mechanics, likely Zellij first.

It owns the friendly product layer:

* session lobby,
* reconnect UX,
* visible in-session pane controls,
* background workspaces,
* layouts,
* command panes,
* metadata,
* project awareness,
* simple install,
* discoverable help.

The core experience is:

```bash
ssh my-server
nomux
```

```text
NoMux found 2 running workspaces.

[Enter] Reconnect to my-app
[n]     New workspace
[?]     Help
```

After reconnecting, the user should also see how to operate the workspace:

```text
NoMux: my-app  |  [NoMux] actions  [NoMux s] shell  [NoMux v] split  [NoMux d] detach
```

That combined lobby plus in-session control layer is the product.
