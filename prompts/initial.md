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
* which commands/panes are inside,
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
* close pane,
* start command,
* project selection.

Keybindings can exist, but they should not be the only way to understand the app.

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

NoMux: my-app  |  [a] add command  [s] shell  [r] rename  [d] detach  [?] help
```

Pane labels matter. Users should know what each pane is.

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

---

# 8. Implementation Strategy

## Recommendation

Build NoMux as:

> A Rust CLI/product distribution that vendors Zellij, generates NoMux-specific layouts/configs, owns a NoMux session metadata registry, and later adds optional NoMux Zellij plugins.

Do not build a multiplexer from scratch.

Do not fork Zellij initially.

Do not start with a desktop GUI.

Do not make the first version depend on cloud sync.

## 8.1 Architecture

```text
NoMux
├── nomux CLI
├── session lobby TUI
├── NoMux metadata registry
├── generated layouts
├── generated backend config
├── vendored Zellij binary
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

## 8.4 NoMux owns the product experience

Zellij owns terminal mechanics.

NoMux owns:

* CLI,
* install/update,
* session lobby,
* project detection,
* metadata,
* layout selection,
* command templates,
* labels,
* background workspace creation,
* reconnect behavior,
* friendly help,
* optional future sync.

---

# 9. NoMux Components

## 9.1 CLI

The CLI is the main product surface.

Initial commands:

```bash
nomux
nomux new
nomux attach
nomux attach <workspace>
nomux sessions
nomux start <template> --detach
nomux kill <workspace>
nomux doctor
nomux config
nomux config open
nomux config reset
nomux version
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

This metadata can be approximate in v1.

Backend liveness is the source of truth.

Metadata gives human meaning.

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
```

Do not over-abstract too early. Keep it pragmatic.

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

# 11. Background Workspace UX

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

# 12. MVP Scope

## 12.1 MVP must include

### CLI

```bash
nomux
nomux new
nomux attach
nomux sessions
nomux start <template> --detach
nomux kill <workspace>
nomux doctor
```

### Session lobby

* list running NoMux workspaces,
* show detached/attached status,
* show project path if known,
* show layout,
* show pane count,
* show recent activity timestamp,
* default reconnect action.

### Workspace creation

* create new named workspace,
* choose simple/default/dev/monitor layout,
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
* show friendly names.

### Basic command panes

* shell pane,
* custom command pane,
* saved command pane,
* long-running command pane.

### Help

There must be obvious help.

```text
? = help
Enter = default action
n = new workspace
d = detach
q = quit/close where safe
```

## 12.2 MVP should include

* project detection,
* git branch display,
* recent workspaces,
* basic config file,
* custom saved commands,
* basic layout selection,
* `nomux doctor`,
* safe cleanup for stale metadata.

## 12.3 MVP should not include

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
* forced agent-specific workflow.

---

# 13. Phase Plan

## Phase 0: Technical spike

Goal: prove backend feasibility.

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
* metadata can be associated with backend session.

No fancy UI yet.

## Phase 1: Real MVP

Goal: usable by early adopters.

Build:

* Rust CLI,
* session lobby,
* Zellij backend adapter,
* metadata registry,
* basic layouts,
* background workspace creation,
* attach/reconnect,
* `doctor`.

At this stage, the app should already feel useful.

## Phase 2: Command templates

Goal: make real work smooth.

Add:

* saved commands,
* project-level commands,
* command picker,
* test/server/log templates,
* custom command flow,
* long-running command flag,
* per-project config.

AI tools can be configured as saved commands, but not promoted to top-level product identity.

## Phase 3: In-session NoMux UI

Goal: stronger app feel inside workspace.

Add optional NoMux Zellij plugin or layout bar:

* visible action bar,
* command palette,
* add pane,
* rename pane,
* detach,
* help,
* session info.

Do not make MVP depend on complex plugin behavior.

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

---

# 14. Security and Trust

NoMux controls terminal processes and may run inside sensitive project directories.

Trust is mandatory.

## 14.1 Open-source local core

The core should be open-source:

* CLI,
* installer,
* layouts,
* configs,
* plugins,
* backend integration.

## 14.2 No telemetry by default

Default: no telemetry.

If telemetry ever exists:

* opt-in,
* explicit,
* inspectable,
* no terminal output,
* no commands,
* no project contents,
* no secrets.

## 14.3 No cloud account required

The local product must work without login.

## 14.4 Credential handling

NoMux should not store AI/API credentials.

Let each command/tool handle its own auth.

## 14.5 Installer safety

Installer should:

* show what it installs,
* verify checksums,
* use pinned versions,
* avoid modifying shell startup files without consent,
* support uninstall,
* support `nomux doctor`.

---

# 15. Packaging

NoMux should be distributed as serious developer tooling.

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

---

# 16. Docs and README Direction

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

and a session lobby screenshot/mockup.

Docs should emphasize:

1. install,
2. first workspace,
3. reconnect after SSH disconnect,
4. background sessions,
5. custom commands,
6. layouts,
7. config,
8. security,
9. advanced backend details.

Do not start docs by explaining Zellij.

---

# 17. Copy and Tone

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

# 18. Important Product Decisions Already Made

## 18.1 Name

Use **NoMux**.

## 18.2 Initial screen

Initial screen should be a **session lobby** when sessions exist.

## 18.3 First question

The first question is:

> “What is already running?”

Not:

> “Which AI agent do you want?”

## 18.4 Commands

Codex, Claude, npm, pytest, logs, dev servers, etc. are commands.

They belong in command templates or pane details, not top-level initial screen.

## 18.5 Backend

Use Zellij as the first substrate.

NoMux owns UX, state, distribution, and product framing.

## 18.6 No scratch mux

Do not build a multiplexer from scratch.

## 18.7 No fork first

Do not fork Zellij initially.

## 18.8 No cloud-first

No account required for local use.

## 18.9 No GUI-first

Terminal-native first. Desktop/mobile/web can come later.

---

# 19. Success Criteria

NoMux MVP is successful if users say:

* “I installed it easily.”
* “I ran `nomux` and saw what was already running.”
* “I reconnected to my server session instantly.”
* “I started a long-running background workspace.”
* “I did not need to learn tmux.”
* “I could run arbitrary commands.”
* “AI tools worked naturally as commands.”
* “I understood what each pane was doing.”
* “I trusted what the tool was doing.”

NoMux MVP fails if users say:

* “It is just Zellij with a config.”
* “I got lost.”
* “I did not know how to reconnect.”
* “I accidentally created duplicate sessions.”
* “I lost a running command.”
* “I had to learn Zellij first.”
* “It felt like a hardcoded Claude/Codex launcher.”
* “The installer felt unsafe.”
* “It required cloud login for basic use.”

---

# 20. Final Product Definition

NoMux is an open-source, terminal-native workspace manager that makes long-running terminal sessions visible, reconnectable, and easy to use.

It uses a mature multiplexer backend for terminal mechanics, likely Zellij first.

It owns the friendly product layer:

* session lobby,
* reconnect UX,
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

That is the product.
