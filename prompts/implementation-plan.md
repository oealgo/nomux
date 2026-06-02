# NoMux Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build NoMux from product specification to a validated terminal-native MVP that makes session reconnect and core pane operations discoverable without requiring backend multiplexer shortcut knowledge.

**Architecture:** Start with a Rust CLI that wraps a Zellij backend through a narrow adapter, stores NoMux-owned metadata, and presents two product surfaces: a pre-attach session lobby and an in-session control layer. Phase 0 proves backend/session, in-session control, and install ownership feasibility before the real MVP is implemented.

**Tech Stack:** Rust, `clap`, `serde`, `serde_json`, `toml`, `ratatui`, `crossterm`, Zellij CLI/layouts/plugins as needed, shell integration tests, manual SSH/terminal validation.

---

## Source Spec

Primary product spec: `prompts/initial.md`

Do not implement behavior that contradicts the spec. If backend limitations force a narrower product, update `prompts/initial.md` before broad implementation.

---

## Phase Summary

| Phase | Purpose | Exit Gate |
| --- | --- | --- |
| 0A Backend/session spike | Prove Zellij can support session lifecycle and metadata association. | Detached session can be created, listed, reattached, and stale metadata is detected. |
| 0B In-session interaction spike | Prove visible NoMux controls can operate panes without stealing normal typing. | New shell, split, close, rename, detach, and help work from NoMux controls in common terminal apps. |
| 0C Install/backend ownership spike | Prove backend discovery/ownership and `doctor` diagnostics. | `nomux doctor` explains backend availability, config, terminal capability, and file ownership. |
| 1 MVP | Build the smallest useful NoMux product. | A new user can create/reconnect and operate panes without backend shortcuts. |
| 1.5 Dogfood hardening | Validate and fix real terminal/SSH usability. | Validation matrix passes or documented scope is narrowed. |
| 2 Workflow breadth | Add better pane operations, layouts, saved commands, and project config. | Real dev workflows are smooth without changing product identity. |
| 3 Rich in-session UI | Upgrade action menu into richer command palette/control layer. | Common operations are faster, still discoverable, and mouse/fuzzy search are optional. |
| 3.5 App shell menu | Add compact top menu, bottom status, and optional Zellij plugin mouse controls. | NoMux feels like a discoverable terminal app while preserving compact fallback mode. |
| 4 Daemon only if needed | Add daemon only for needs proven impossible otherwise. | Concrete need exists for activity/notification/status tracking. |
| 5 Optional commercial layer | Add sync/team/companion features without weakening local core. | Local open core remains complete and trustworthy. |

## Current Status

As of 2026-06-02, the Phase 0 through Phase 3 terminal-native code surfaces
are implemented and covered by automated tests. The detailed scaffold tasks
below are retained as implementation history; the real open work is:

- complete manual terminal validation from Phase 1.5,
- validate SSH, small terminals, and nested mux behavior with a human-attached
  session,
- use `prompts/phase3-5-app-shell-menu.md` as the next product phase for a
  top menu, compact bottom status strip, and optional Zellij plugin mouse UI,
- use `prompts/phase3-5-implementation-plan.md` for the detailed Phase 3.5
  task breakdown and test/validation gates,
- use `scripts/manual/phase0_validation.sh` and
  `scripts/manual/ssh_validation.md` as the repeatable validation path,
- keep Phase 4 closed as "no daemon now" unless the criteria in
  `prompts/daemon-decision.md` become true,
- avoid starting sync/team/commercial work until the local terminal core has
  passed manual validation.

### Active Implementation Backlog

Use this section as the source of truth for open work. The detailed phase
checklists below remain useful for auditing what was planned and why, but many
of their unchecked scaffold items have already been implemented in the current
codebase and should not be treated as live backlog without checking `git log`,
tests, and source files.

- [x] Implement terminal-native Phase 0 through Phase 3 code surfaces.
- [x] Add automated coverage for config, metadata, workspace lifecycle, backend
  parsing, action dispatch, layouts, saved commands, pane presets, palette, and
  contextual help.
- [x] Add repeatable non-interactive validation:
  `scripts/manual/phase0_validation.sh`.
- [x] Add one-command bounded local validation preflight:
  `scripts/manual/preflight_validation.sh`.
- [x] Add repeatable bounded attached PTY F-key smoke:
  `scripts/manual/pty_fkey_smoke.py`.
- [x] Add repeatable bounded attached PTY pane-program smoke:
  `scripts/manual/pty_program_smoke.py`.
- [x] Add repeatable bounded nested-mux smoke:
  `scripts/manual/nested_mux_smoke.py`.
- [x] Add repeatable bounded small-terminal PTY smoke:
  `scripts/manual/pty_small_terminal_smoke.py`.
- [x] Add repeatable bounded SSH preflight smoke:
  `scripts/manual/ssh_smoke.py`.
- [x] Add physical F-key byte capture helper:
  `scripts/manual/function_key_probe.py`.
- [x] Add release-readiness gate for incomplete dogfood matrix rows:
  `scripts/manual/release_gate.sh`.
- [x] Add safe matrix-row updater for completed validation evidence:
  `scripts/manual/apply_validation_result.py`.
- [x] Add human-attached SSH/terminal validation checklist:
  `scripts/manual/ssh_validation.md`.
- [x] Record the Phase 4 daemon decision:
  `prompts/daemon-decision.md`.
- [x] Record bounded Linux Codex PTY attach/F-key smoke evidence in
  `docs/validation-log.md`.
- [ ] Run attached interactive validation in a real Linux terminal.
- [ ] Run SSH validation against a Linux host.
- [ ] Run nested `tmux` and nested Zellij validation.
- [ ] Run full-screen pane program validation for `nvim`, `less`, `htop`, a
  REPL, and an AI CLI if available.
- [ ] Run macOS Terminal.app validation.
- [ ] Run iTerm2 validation.
- [ ] Update `docs/validation-log.md` with the exact environments, failures,
  fixes, and release-impact decision for each manual run.
- [ ] Only after those checks pass or scope is explicitly narrowed, decide
  whether the MVP can be called release-ready.

---

## Historical Planned File Structure

This was the planned Phase 0 file structure. It is kept as design history and
for responsibility mapping; the active backlog above is authoritative for
remaining work.

```text
Cargo.toml
src/main.rs
src/cli.rs
src/commands/mod.rs
src/commands/doctor.rs
src/commands/sessions.rs
src/commands/workspace.rs
src/backend/mod.rs
src/backend/zellij.rs
src/control/mod.rs
src/control/actions.rs
src/config.rs
src/metadata.rs
src/paths.rs
src/ui/mod.rs
src/ui/lobby.rs
src/ui/help.rs
tests/cli_smoke.rs
tests/metadata_state.rs
tests/zellij_backend_smoke.rs
tests/fixtures/config/valid.toml
tests/fixtures/config/invalid.toml
layouts/simple.kdl
scripts/manual/phase0_validation.sh
scripts/manual/ssh_validation.md
```

Responsibilities:

- `src/main.rs`: binary entrypoint, error reporting, process exit codes.
- `src/cli.rs`: `clap` command definitions only.
- `src/commands/*`: command orchestration for user-facing commands.
- `src/backend/mod.rs`: backend trait and backend-neutral types.
- `src/backend/zellij.rs`: Zellij CLI/layout/plugin integration.
- `src/control/*`: NoMux action model and control-entry behavior.
- `src/config.rs`: user/project config loading and precedence.
- `src/metadata.rs`: NoMux metadata schema, persistence, stale-state reconciliation.
- `src/paths.rs`: config/data/cache path resolution.
- `src/ui/*`: lobby/help/action menu display logic.
- `tests/*`: integration tests that avoid real Zellij unless named `zellij_*`.
- `layouts/simple.kdl`: smallest reliable backend layout.
- `scripts/manual/*`: repeatable manual validation for terminals/SSH.

---

## Common Acceptance Criteria

All phases must preserve these constraints:

- No ordinary printable key is globally captured while typing into a pane.
- A user who remembers only `nomux` can find reconnect, help, detach, split, close, and new shell.
- NoMux never asks users to run raw Zellij commands for normal workflows.
- Detach never means close or kill.
- Close pane and kill workspace are visibly different.
- Metadata never stores terminal output, environment variables, command output, or secrets.
- `doctor` gives actionable messages, not raw dumps.
- Desktop/web/mobile GUI work does not begin before the terminal-native core is validated.

---

## Phase 0A: Backend And Session Spike

Historical checklist: the current implementation has moved beyond this spike.
Do not treat unchecked boxes in this section as live work without first checking
the current source tree and test suite.

**Goal:** Prove Zellij can support NoMux session lifecycle and metadata truth model.

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs`
- Create: `src/cli.rs`
- Create: `src/backend/mod.rs`
- Create: `src/backend/zellij.rs`
- Create: `src/metadata.rs`
- Create: `src/paths.rs`
- Create: `tests/metadata_state.rs`
- Create: `tests/zellij_backend_smoke.rs`
- Create: `layouts/simple.kdl`

### Task 0A.1: Scaffold Rust CLI

- [ ] Create `Cargo.toml`.

```toml
[package]
name = "nomux"
version = "0.1.0"
edition = "2021"
license = "MIT OR Apache-2.0"

[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive"] }
directories = "5"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "1"
toml = "0.8"
uuid = { version = "1", features = ["v4", "serde"] }

[dev-dependencies]
assert_cmd = "2"
predicates = "3"
tempfile = "3"
```

- [ ] Create `src/main.rs`.

```rust
mod cli;

use clap::Parser;

fn main() {
    let cli = cli::Cli::parse();
    if let Err(err) = cli::run(cli) {
        eprintln!("nomux: {err}");
        std::process::exit(1);
    }
}
```

- [ ] Create `src/cli.rs`.

```rust
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "nomux", version, about = "Friendly terminal workspaces without mux pain")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    New {
        #[arg(long)]
        layout: Option<String>,
        #[arg(long)]
        detach: bool,
        name: Option<String>,
    },
    Attach {
        workspace: Option<String>,
    },
    Sessions,
    Start {
        template: String,
        #[arg(long)]
        detach: bool,
    },
    Kill {
        workspace: String,
        #[arg(long)]
        yes: bool,
    },
    Doctor,
}

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        None => {
            println!("NoMux session lobby spike");
            Ok(())
        }
        Some(Command::New { layout, detach, name }) => {
            println!(
                "new workspace: name={} layout={} detach={}",
                name.unwrap_or_else(|| "default".to_string()),
                layout.unwrap_or_else(|| "simple".to_string()),
                detach
            );
            Ok(())
        }
        Some(Command::Attach { workspace }) => {
            println!("attach workspace: {}", workspace.unwrap_or_else(|| "default".to_string()));
            Ok(())
        }
        Some(Command::Sessions) => {
            println!("sessions");
            Ok(())
        }
        Some(Command::Start { template, detach }) => {
            println!("start template: {template} detach={detach}");
            Ok(())
        }
        Some(Command::Kill { workspace, yes }) => {
            println!("kill workspace: {workspace} yes={yes}");
            Ok(())
        }
        Some(Command::Doctor) => {
            println!("NoMux doctor spike");
            Ok(())
        }
    }
}
```

- [ ] Run:

```bash
cargo test
```

Expected: build succeeds and zero tests run.

- [ ] Commit:

```bash
git add Cargo.toml src/main.rs src/cli.rs
git commit -m "chore: scaffold nomux cli"
```

### Task 0A.2: Define Metadata Schema

- [ ] Create `src/metadata.rs`.

```rust
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
use uuid::Uuid;

pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceMetadata {
    pub schema_version: u32,
    pub id: Uuid,
    pub display_name: String,
    pub backend: String,
    pub backend_session: String,
    pub project_path: Option<String>,
    pub branch: Option<String>,
    pub layout: String,
    pub created_at: String,
    pub updated_at: String,
    pub panes: Vec<PaneMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PaneMetadata {
    pub id: String,
    pub label: String,
    pub kind: PaneKind,
    pub command: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PaneKind {
    Shell,
    Command,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconciledState {
    Normal,
    StaleMetadata,
    UnmanagedBackendSession,
}

impl WorkspaceMetadata {
    pub fn new(display_name: String, project_path: Option<String>, layout: String) -> Self {
        let id = Uuid::new_v4();
        let backend_session = format!("nomux-{id}");
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            id,
            display_name,
            backend: "zellij".to_string(),
            backend_session,
            project_path,
            branch: None,
            layout,
            created_at: "1970-01-01T00:00:00Z".to_string(),
            updated_at: "1970-01-01T00:00:00Z".to_string(),
            panes: vec![PaneMetadata {
                id: "pane-shell".to_string(),
                label: "shell".to_string(),
                kind: PaneKind::Shell,
                command: None,
            }],
        }
    }
}

pub fn write_metadata(path: &Path, metadata: &WorkspaceMetadata) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_vec_pretty(metadata)?)?;
    Ok(())
}

pub fn read_metadata(path: &Path) -> anyhow::Result<WorkspaceMetadata> {
    let bytes = fs::read(path)?;
    Ok(serde_json::from_slice(&bytes)?)
}

pub fn reconcile(metadata_exists: bool, backend_exists: bool) -> ReconciledState {
    match (metadata_exists, backend_exists) {
        (true, true) => ReconciledState::Normal,
        (true, false) => ReconciledState::StaleMetadata,
        (false, true) => ReconciledState::UnmanagedBackendSession,
        (false, false) => ReconciledState::StaleMetadata,
    }
}
```

- [ ] Create `tests/metadata_state.rs`.

```rust
#[path = "../src/metadata.rs"]
mod metadata;

use metadata::{reconcile, ReconciledState, WorkspaceMetadata, CURRENT_SCHEMA_VERSION};

#[test]
fn new_workspace_metadata_has_schema_and_backend_session() {
    let meta = WorkspaceMetadata::new(
        "my-app".to_string(),
        Some("/tmp/my-app".to_string()),
        "simple".to_string(),
    );

    assert_eq!(meta.schema_version, CURRENT_SCHEMA_VERSION);
    assert_eq!(meta.display_name, "my-app");
    assert_eq!(meta.backend, "zellij");
    assert!(meta.backend_session.starts_with("nomux-"));
    assert_eq!(meta.panes[0].label, "shell");
}

#[test]
fn reconciliation_names_stale_metadata() {
    assert_eq!(reconcile(true, false), ReconciledState::StaleMetadata);
}

#[test]
fn reconciliation_names_unmanaged_backend_session() {
    assert_eq!(reconcile(false, true), ReconciledState::UnmanagedBackendSession);
}
```

- [ ] Run:

```bash
cargo test --test metadata_state
```

Expected: all metadata tests pass.

- [ ] Commit:

```bash
git add src/metadata.rs tests/metadata_state.rs
git commit -m "feat: add workspace metadata model"
```

### Task 0A.3: Define Backend Trait And Zellij Adapter Shape

- [ ] Create `src/backend/mod.rs`.

```rust
pub mod zellij;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendSession {
    pub name: String,
    pub attached: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDirection {
    Right,
    Down,
}

pub trait Backend {
    fn list_sessions(&self) -> anyhow::Result<Vec<BackendSession>>;
    fn create_session(&self, name: &str, layout: &str, detached: bool) -> anyhow::Result<()>;
    fn attach_session(&self, name: &str) -> anyhow::Result<()>;
    fn kill_session(&self, name: &str) -> anyhow::Result<()>;
    fn split_pane(&self, session: &str, direction: SplitDirection) -> anyhow::Result<()>;
    fn close_active_pane(&self, session: &str) -> anyhow::Result<()>;
    fn rename_active_pane(&self, session: &str, label: &str) -> anyhow::Result<()>;
}
```

- [ ] Create `src/backend/zellij.rs`.

```rust
use super::{Backend, BackendSession, SplitDirection};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct ZellijBackend {
    binary: String,
}

impl ZellijBackend {
    pub fn new(binary: impl Into<String>) -> Self {
        Self { binary: binary.into() }
    }

    pub fn version(&self) -> anyhow::Result<String> {
        let output = Command::new(&self.binary).arg("--version").output()?;
        if !output.status.success() {
            anyhow::bail!("zellij --version exited with {}", output.status);
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}

impl Backend for ZellijBackend {
    fn list_sessions(&self) -> anyhow::Result<Vec<BackendSession>> {
        let output = Command::new(&self.binary).arg("list-sessions").output()?;
        if !output.status.success() {
            anyhow::bail!("zellij list-sessions exited with {}", output.status);
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| BackendSession {
                name: line.split_whitespace().next().unwrap_or(line).to_string(),
                attached: None,
            })
            .collect())
    }

    fn create_session(&self, name: &str, layout: &str, detached: bool) -> anyhow::Result<()> {
        let mut command = Command::new(&self.binary);
        command.args(["--layout", layout, "attach"]);
        if detached {
            command.arg("--create-background");
        } else {
            command.arg("--create");
        }
        command.arg(name);

        let status = command.status()?;
        if !status.success() {
            anyhow::bail!("zellij create session exited with {status}");
        }
        Ok(())
    }

    fn attach_session(&self, name: &str) -> anyhow::Result<()> {
        let status = Command::new(&self.binary).args(["attach", name]).status()?;
        if !status.success() {
            anyhow::bail!("zellij attach exited with {status}");
        }
        Ok(())
    }

    fn kill_session(&self, name: &str) -> anyhow::Result<()> {
        let status = Command::new(&self.binary).args(["kill-session", name]).status()?;
        if !status.success() {
            anyhow::bail!("zellij kill-session exited with {status}");
        }
        Ok(())
    }

    fn split_pane(&self, _session: &str, _direction: SplitDirection) -> anyhow::Result<()> {
        anyhow::bail!("split pane requires Phase 0B control mechanism")
    }

    fn close_active_pane(&self, _session: &str) -> anyhow::Result<()> {
        anyhow::bail!("close pane requires Phase 0B control mechanism")
    }

    fn rename_active_pane(&self, _session: &str, _label: &str) -> anyhow::Result<()> {
        anyhow::bail!("rename pane requires Phase 0B control mechanism")
    }
}
```

- [ ] Create `layouts/simple.kdl`.

```kdl
layout {
    pane name="shell"
}
```

- [ ] Run:

```bash
cargo test
```

Expected: all tests pass.

- [ ] Commit:

```bash
git add src/backend/mod.rs src/backend/zellij.rs layouts/simple.kdl
git commit -m "feat: add zellij backend adapter shape"
```

### Task 0A.4: Manual Backend Validation

- [ ] Check Zellij availability.

```bash
zellij --version
```

Expected: prints Zellij version. If missing, record this as a Phase 0C install/backend ownership finding.

- [ ] Create a detached session manually through the spike binary.

```bash
cargo run -- new --layout layouts/simple.kdl --detach phase0-manual
```

Expected: no crash. If Zellij invocation fails because CLI flags differ, update `src/backend/zellij.rs` and record the exact working command.

- [ ] List sessions.

```bash
zellij list-sessions
```

Expected: a session named with the NoMux-generated or manual spike name appears.

- [ ] Attach and detach using Zellij to validate backend mechanics.

```bash
zellij attach phase0-manual
```

Expected: the session opens. Detach using the backend's detach path and record whether NoMux can replace or wrap it.

- [ ] Kill test session.

```bash
zellij kill-session phase0-manual
```

Expected: session is removed.

- [ ] Record results in `prompts/phase0-findings.md`.

Required entries:

```md
# Phase 0 Findings

## Backend/session

- Zellij version:
- Session create command that worked:
- Detached session behavior:
- Attach behavior:
- Attached/detached state visibility:
- Pane count visibility:
- Metadata stale-state approach:
- Blockers:
```

Commit:

```bash
git add prompts/phase0-findings.md
git commit -m "docs: record phase 0 backend findings"
```

---

## Phase 0B: In-Session Interaction Spike

**Goal:** Prove NoMux can provide visible in-session pane actions without breaking normal terminal input.

**Files:**
- Create: `src/control/mod.rs`
- Create: `src/control/actions.rs`
- Create: `tests/control_actions.rs`
- Modify: `src/backend/mod.rs`
- Modify: `src/backend/zellij.rs`
- Modify: `prompts/phase0-findings.md`

### Task 0B.1: Define Action Model

- [ ] Create `src/control/actions.rs`.

```rust
use crate::backend::SplitDirection;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    OpenActions,
    NewShell,
    RunCommand(String),
    Split(SplitDirection),
    ClosePane,
    RenamePane(String),
    Detach,
    Help,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionLabel {
    pub label: &'static str,
    pub description: &'static str,
    pub dangerous: bool,
}

pub fn essential_actions() -> Vec<ActionLabel> {
    vec![
        ActionLabel { label: "New shell", description: "Open a shell in a new pane", dangerous: false },
        ActionLabel { label: "Split right", description: "Split the active pane to the right", dangerous: false },
        ActionLabel { label: "Split down", description: "Split the active pane downward", dangerous: false },
        ActionLabel { label: "Close pane", description: "Close the active pane", dangerous: true },
        ActionLabel { label: "Rename pane", description: "Change the active pane label", dangerous: false },
        ActionLabel { label: "Detach", description: "Leave the workspace running in the background", dangerous: false },
        ActionLabel { label: "Help", description: "Show NoMux actions for this workspace", dangerous: false },
    ]
}
```

- [ ] Create `src/control/mod.rs`.

```rust
pub mod actions;
```

- [ ] Add module declaration to `src/main.rs`.

```rust
mod backend;
mod cli;
mod control;
mod metadata;
```

- [ ] Create `tests/control_actions.rs`.

```rust
#[path = "../src/backend/mod.rs"]
mod backend;
#[path = "../src/control/actions.rs"]
mod actions;

#[test]
fn essential_actions_include_safe_core_operations() {
    let labels: Vec<_> = actions::essential_actions()
        .into_iter()
        .map(|action| action.label)
        .collect();

    assert!(labels.contains(&"New shell"));
    assert!(labels.contains(&"Split right"));
    assert!(labels.contains(&"Split down"));
    assert!(labels.contains(&"Close pane"));
    assert!(labels.contains(&"Rename pane"));
    assert!(labels.contains(&"Detach"));
    assert!(labels.contains(&"Help"));
}

#[test]
fn close_pane_is_marked_dangerous() {
    let close = actions::essential_actions()
        .into_iter()
        .find(|action| action.label == "Close pane")
        .expect("close action exists");

    assert!(close.dangerous);
}
```

- [ ] Run:

```bash
cargo test control_actions
```

Expected: tests pass.

- [ ] Commit:

```bash
git add src/main.rs src/control/mod.rs src/control/actions.rs tests/control_actions.rs
git commit -m "feat: define in-session action model"
```

### Task 0B.2: Choose Control Mechanism Experiment

- [ ] Test candidate control entries in local terminal and SSH:

```text
Candidate A: function key such as F1/F2
Candidate B: control chord such as Ctrl-Space
Candidate C: configurable prefix sequence
Candidate D: mouse/action-bar click where supported
```

- [ ] For each candidate, record:

```md
## Control entry candidate

- Candidate:
- Works in local terminal:
- Works over SSH:
- Works inside tmux:
- Works inside Zellij:
- Conflicts with shell/editor:
- Discoverability:
- Decision:
```

- [ ] Add results to `prompts/phase0-findings.md`.

Commit:

```bash
git add prompts/phase0-findings.md
git commit -m "docs: record control entry findings"
```

### Task 0B.3: Prove Pane Actions

- [ ] Implement the smallest working mechanism for these actions using Zellij CLI, generated layouts, plugin, or keybinding integration:

```text
New shell
Split right
Split down
Close pane
Rename pane
Detach
Help
```

- [ ] Manual validation command:

```bash
cargo run -- new --layout layouts/simple.kdl phase0-actions
```

- [ ] Validate inside workspace:

```text
1. Type: echo normal typing works
2. Open NoMux actions using chosen control entry.
3. Create a new shell pane.
4. Split active pane.
5. Rename active pane to "renamed".
6. Close an idle pane.
7. Open help.
8. Detach.
9. Reattach.
```

Expected:

```text
Normal typing appears in shell.
NoMux actions are visible.
No raw backend shortcut knowledge is required.
Close pane confirmation appears when state is unknown or running.
Detach leaves workspace alive.
Reattach returns to workspace.
```

- [ ] Test inside full-screen terminal programs:

```bash
nvim
less Cargo.toml
htop
python3
```

Expected: printable typing and common controls work; NoMux controls do not steal ordinary letters.

- [ ] Record findings in `prompts/phase0-findings.md`.

Commit:

```bash
git add src/backend src/control prompts/phase0-findings.md
git commit -m "feat: prove visible pane actions"
```

---

## Phase 0C: Install And Backend Ownership Spike

**Goal:** Decide whether MVP locates, downloads, or bundles Zellij, and make `doctor` useful.

**Files:**
- Create: `src/commands/doctor.rs`
- Create: `src/paths.rs`
- Create: `src/config.rs`
- Create: `tests/cli_smoke.rs`
- Create: `tests/fixtures/config/valid.toml`
- Create: `tests/fixtures/config/invalid.toml`
- Modify: `src/main.rs`
- Modify: `src/cli.rs`
- Modify: `prompts/phase0-findings.md`

### Task 0C.1: Add Config Shape And Defaults

- [ ] Create `src/config.rs`.

```rust
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    #[serde(default)]
    pub workspace: WorkspaceConfig,
    #[serde(default)]
    pub ui: UiConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceConfig {
    pub default_layout: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UiConfig {
    pub show_action_bar: bool,
    pub mouse: String,
    pub unicode: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            workspace: WorkspaceConfig::default(),
            ui: UiConfig::default(),
        }
    }
}

impl Default for WorkspaceConfig {
    fn default() -> Self {
        Self {
            default_layout: "simple".to_string(),
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            show_action_bar: true,
            mouse: "auto".to_string(),
            unicode: "auto".to_string(),
        }
    }
}

pub fn load_config(path: &Path) -> anyhow::Result<Config> {
    if !path.exists() {
        return Ok(Config::default());
    }
    let text = fs::read_to_string(path)?;
    Ok(toml::from_str(&text)?)
}
```

- [ ] Create fixtures.

`tests/fixtures/config/valid.toml`:

```toml
[workspace]
default_layout = "simple"

[ui]
show_action_bar = true
mouse = "auto"
unicode = "auto"
```

`tests/fixtures/config/invalid.toml`:

```toml
[workspace
default_layout = "simple"
```

- [ ] Add config tests to `tests/metadata_state.rs` or create `tests/config_state.rs`.

```rust
#[path = "../src/config.rs"]
mod config;

use std::path::Path;

#[test]
fn missing_config_uses_defaults() {
    let loaded = config::load_config(Path::new("/definitely/missing/nomux/config.toml")).unwrap();
    assert_eq!(loaded.workspace.default_layout, "simple");
    assert!(loaded.ui.show_action_bar);
}

#[test]
fn valid_config_parses() {
    let loaded = config::load_config(Path::new("tests/fixtures/config/valid.toml")).unwrap();
    assert!(loaded.ui.show_action_bar);
    assert_eq!(loaded.ui.mouse, "auto");
}

#[test]
fn invalid_config_errors() {
    let error = config::load_config(Path::new("tests/fixtures/config/invalid.toml"))
        .expect_err("invalid config must fail");
    assert!(error.to_string().contains("TOML"));
}
```

- [ ] Run:

```bash
cargo test --test config_state
```

Expected: config tests pass.

- [ ] Commit:

```bash
git add src/config.rs tests/config_state.rs tests/fixtures/config
git commit -m "feat: add config defaults"
```

### Task 0C.2: Add Doctor Diagnostics

- [ ] Create `src/commands/mod.rs`.

```rust
pub mod doctor;
```

- [ ] Create `src/commands/doctor.rs`.

```rust
use crate::backend::zellij::ZellijBackend;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorReport {
    pub zellij: String,
    pub config: String,
    pub metadata: String,
    pub terminal: String,
}

pub fn build_report() -> DoctorReport {
    let backend = ZellijBackend::new("zellij");
    let zellij = match backend.version() {
        Ok(version) => format!("found {version}"),
        Err(err) => format!("not usable: {err}"),
    };

    DoctorReport {
        zellij,
        config: "config parser covered by Phase 0C.1 tests".to_string(),
        metadata: "metadata directory check is part of Phase 1 MVP".to_string(),
        terminal: terminal_summary(),
    }
}

fn terminal_summary() -> String {
    let term = std::env::var("TERM").unwrap_or_else(|_| "unknown".to_string());
    let inside_tmux = std::env::var("TMUX").is_ok();
    let inside_zellij = std::env::var("ZELLIJ").is_ok();
    format!("TERM={term} tmux={inside_tmux} zellij={inside_zellij}")
}

pub fn print_report(report: &DoctorReport) {
    println!("Zellij: {}", report.zellij);
    println!("Config: {}", report.config);
    println!("Metadata: {}", report.metadata);
    println!("Terminal: {}", report.terminal);
}
```

- [ ] Update `src/main.rs`.

```rust
mod backend;
mod cli;
mod commands;
mod config;
mod control;
mod metadata;
```

- [ ] Update the `Doctor` branch in `src/cli.rs`.

```rust
Some(Command::Doctor) => {
    let report = crate::commands::doctor::build_report();
    crate::commands::doctor::print_report(&report);
    Ok(())
}
```

- [ ] Create `tests/cli_smoke.rs`.

```rust
use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn doctor_prints_actionable_sections() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("doctor")
        .assert()
        .success()
        .stdout(contains("Zellij:"))
        .stdout(contains("Config:"))
        .stdout(contains("Metadata:"))
        .stdout(contains("Terminal:"));
}
```

- [ ] Run:

```bash
cargo test cli_smoke
```

Expected: doctor smoke test passes even if Zellij is missing, because the report explains the failure.

- [ ] Commit:

```bash
git add src/main.rs src/cli.rs src/commands tests/cli_smoke.rs
git commit -m "feat: add doctor diagnostics"
```

### Task 0C.3: Backend Ownership Decision

- [ ] Compare options:

```text
Option 1: Use zellij on PATH for MVP.
Option 2: Download pinned Zellij during install.
Option 3: Bundle Zellij in release tarballs.
```

- [ ] Record decision in `prompts/phase0-findings.md`:

```md
## Backend ownership

- MVP backend option:
- Supported platforms:
- How version is checked:
- How checksums are verified:
- Where managed backend files live:
- How user-owned Zellij config is avoided:
- Uninstall behavior:
- Reason:
```

- [ ] Commit:

```bash
git add prompts/phase0-findings.md
git commit -m "docs: decide mvp backend ownership"
```

---

## Phase 1: Real MVP

**Goal:** Ship a small, usable NoMux that validates the core product promise.

Historical checklist: most implementation items in this section are now
covered by the current code and automated tests. Remaining MVP risk is tracked
in **Active Implementation Backlog** and Phase 1.5 manual validation, not by
the unchecked scaffold boxes below.

**Build checklist:**

- [ ] Replace spike printouts with real command orchestration in `src/commands/workspace.rs`.
- [ ] Implement `nomux` default lobby behavior:
  - no sessions: start workspace screen,
  - one relevant session: reconnect default,
  - multiple sessions: session lobby,
  - stale metadata: stale warning and cleanup option.
- [ ] Implement metadata write on workspace creation.
- [ ] Implement metadata/backend reconciliation before lobby display.
- [ ] Implement duplicate workspace-name rejection or disambiguation.
- [ ] Implement `nomux new`.
- [ ] Implement `nomux attach <workspace>`.
- [ ] Implement `nomux sessions`.
- [ ] Implement `nomux start monitor --detach`.
- [ ] Implement conservative `nomux kill <workspace>` confirmation.
- [ ] Implement non-interactive `nomux kill <workspace> --yes`.
- [ ] Implement visible in-session actions:
  - new shell,
  - run command,
  - split right/down,
  - close pane,
  - rename pane,
  - detach,
  - help.
- [ ] Implement first-run hint:

```text
Tip: Press NoMux for actions. Use NoMux d to detach safely.
```

- [ ] Implement small-terminal action-bar shortening.
- [ ] Implement ASCII fallback.
- [ ] Expand `nomux doctor` with:
  - metadata path checks,
  - config parse checks,
  - terminal capability checks,
  - nested mux detection,
  - backend version checks.

**Automated tests:**

- [ ] `cargo test --test metadata_state`
- [ ] `cargo test --test config_state`
- [ ] `cargo test cli_smoke`
- [ ] CLI test: `nomux sessions` exits successfully with no metadata.
- [ ] CLI test: invalid config returns non-zero and names the config path.
- [ ] CLI test: `nomux doctor` exits zero and prints actionable sections.

**Manual MVP acceptance:**

- [ ] Fresh install, run `nomux`, see no-session start path.
- [ ] Create workspace and see visible NoMux actions.
- [ ] Type normal shell text without triggering NoMux controls.
- [ ] Open a new shell pane from visible UI.
- [ ] Split pane from visible UI.
- [ ] Rename pane.
- [ ] Close idle pane.
- [ ] Attempt to close running pane and see confirmation.
- [ ] Detach from visible UI.
- [ ] Reconnect by running `nomux`.
- [ ] Start `monitor` detached and reconnect.
- [ ] Run inside SSH.
- [ ] Run inside existing `tmux` or Zellij and check warning/fallback.

**Exit gate:** A user who knows only `nomux` can create or reconnect, find help, open/split/close panes, and detach safely.

---

## Phase 1.5: Dogfood And Usability Hardening

**Goal:** Make the MVP trustworthy before adding breadth.

**Checklist:**

- [x] Add repeatable manual validation artifacts:
  - `scripts/manual/phase0_validation.sh`,
  - `scripts/manual/preflight_validation.sh`,
  - `scripts/manual/ssh_validation.md`.
- [x] Add bounded automated SSH preflight:
  - `scripts/manual/ssh_smoke.py`.
- [x] Run the non-interactive validation matrix on Linux local terminal.
- [ ] Run the attached-interactive validation matrix on Linux local terminal.
- [ ] Run the full validation matrix on macOS Terminal.app.
- [ ] Run the full validation matrix on iTerm2.
- [ ] Run SSH validation against a Linux host.
  - Checklist: `scripts/manual/ssh_validation.md`.
- [ ] Test terminals:
  - GNOME Terminal or equivalent,
  - Terminal.app on macOS,
  - iTerm2 on macOS,
  - VS Code integrated terminal,
  - basic `xterm`-compatible terminal.
- [ ] Test pane programs:
  - shell,
  - `nvim`,
  - `less`,
  - `htop`,
  - Python or Node REPL,
  - Codex/Claude-style interactive CLI if available,
  - nested SSH.
- [x] Test no-color mode:

```bash
NO_COLOR=1 nomux doctor
```

- [x] Test ASCII fallback through config:

```toml
[ui]
unicode = "ascii"
```

- [x] Test preferred control entry unavailable and verify fallback is visible.
- [x] Test stale metadata cleanup after external backend kill.
- [x] Test update from older metadata schema fixture.
- [x] Review all destructive copy:
  - close pane,
  - kill workspace,
  - stale cleanup.
- [x] Update README/docs with actual behavior.

**Exit gate:** No critical confusion remains around attach, split, close, detach, control entry, stale metadata, or terminal compatibility.

---

## Phase 2: Better Pane Operations, Layouts, And Command Templates

**Goal:** Make real workflows smooth without expanding into cloud or agent-specific identity.

Historical checklist: Phase 2 code surfaces are implemented. Remaining manual
workflow checks are carried by Phase 1.5 and the full validation matrix.

**Checklist:**

- [x] Add resize pane action.
- [x] Add zoom/unzoom pane action.
- [x] Add clearer pane switcher.
- [x] Evaluate process-aware close confirmation: current Zellij CLI action
  surface does not expose focused-pane foreground process state, so NoMux keeps
  explicit `--yes` CLI confirmation and documents F6 manual validation.
- [x] Add layouts:
  - `simple`,
  - `default`,
  - `dev`,
  - `monitor`,
  - `grid`.
- [x] Add saved commands:
  - list,
  - add,
  - remove,
  - run in new pane.
- [x] Add project config with explicit precedence:
  1. CLI flags,
  2. project config,
  3. user config,
  4. defaults.
- [x] Add command picker without promoting AI tools to top-level product identity.
- [x] Add long-running command flag.
- [x] Add docs for command safety and stored metadata.

**Tests:**

- [x] Config precedence tests.
- [x] Saved command parse/write tests.
- [x] Command execution safety tests.
- [x] Layout generation tests.
- [ ] Manual workflow:
  - dev workspace with shell/tests/server,
  - monitor workspace detached,
  - custom command pane,
  - saved command pane.
  - Non-interactive detached dev/monitor workflow is validated in
    `docs/validation-log.md`; custom/saved command panes still require an
    attached human terminal because pane actions intentionally require `ZELLIJ`.

**Exit gate:** A user can set up common dev/monitor workflows without learning backend config files.

---

## Phase 3: Rich In-Session UI

**Goal:** Improve speed and polish while keeping zero-memorization usability.

Historical checklist: Phase 3 CLI surfaces are implemented. Remaining risk is
manual validation in SSH, nested muxes, small terminals, and full-screen pane
programs.

**Checklist:**

- [x] Add unified fuzzy palette for actions, sessions, saved commands, pane
  presets, layouts, and help topics.
- [x] Evaluate mouse-clickable action bar where reliable: current CLI-rendered
  action bar cannot receive mouse events, so true clickable actions require a
  future in-session plugin. Keyboard-first controls remain the supported Phase
  3 path.
- [x] Add layout switching previews.
- [x] Add command history.
- [x] Add saved pane presets.
- [x] Add richer session info.
- [x] Add better contextual help pages.
- [x] If a plugin is required, keep it small and documented: no plugin is
  required for the current Phase 3 CLI surfaces; a future mouse plugin must be
  limited to rendering/click dispatch and must not become a daemon substitute.
- [ ] Add explicit mouse behavior validation:
  - click a pane to focus it,
  - drag a pane border to resize,
  - use mouse wheel scrollback inside ordinary shell output,
  - use mouse wheel behavior inside `less` and `nvim`,
  - copy text with mouse mode on using the terminal's fallback gesture,
  - toggle mouse mode off with F12 and copy text normally,
  - confirm the action bar does not imply clickable buttons when it is only
    static text.
- [ ] Add future plugin design constraints before implementing clickable NoMux
  controls:
  - clickable areas map only to already-supported NoMux actions,
  - buttons have keyboard-equivalent labels visible beside or inside them,
  - Close Pane requires the same safety confirmation as keyboard/CLI paths,
  - hover is never required because many terminals do not expose it reliably,
  - clicks must not steal normal pane text input except while the NoMux control
    surface is active,
  - mouse support must degrade to the existing action bar in SSH, nested muxes,
    unsupported terminals, and `mouse = "disabled"`.
- [ ] Add mouse settings UX:
  - document `mouse = "auto"`, `"enabled"`, and `"disabled"` in the visible
    help/settings docs,
  - show current mouse state in the action bar when space allows,
  - keep F12 visible as the fastest recovery path when selection/copy feels
    broken.

**Tests:**

- [x] Fuzzy search ranking tests.
- [x] Unified palette discovery/run tests.
- [x] Mouse disabled fallback tests.
- [x] Help content snapshot tests.
- [ ] Manual tests in SSH and small terminals.
- [ ] Manual mouse matrix covering pane focus, border resize, wheel scroll,
  full-screen TUI behavior, copy fallback, F12 toggle, nested mux behavior, and
  disabled-mouse fallback.

**Exit gate:** Rich UI improves speed but is not required to understand the product.

---

## Phase 4: Local Daemon Only If Needed

**Goal:** Add a daemon only when proven necessary.

Allowed reasons:

- More accurate activity tracking.
- Notifications.
- Better process status.
- Local web UI bridge.
- Sync preparation.

Decision:

- [x] Write `prompts/daemon-decision.md`.
- [x] Decide whether a daemon is needed now: no.
- [x] Document why current needs are met by metadata plus backend queries.
- [x] Define privacy boundaries for any future daemon.
- [x] Define start/stop/uninstall and failure requirements for any future daemon.

Exit gate: No daemon exists unless it clearly reduces user confusion or enables a validated feature.

---

## Phase 5: Optional Commercial Layer

**Goal:** Add optional value without weakening the local open core.

Possible features:

- Encrypted sync.
- Cross-device metadata.
- Mobile companion.
- Desktop GUI.
- Web dashboard.
- Push notifications.
- Team workspaces.
- Shared templates.
- Managed remote sessions.

Rules:

- [ ] Local terminal core works without login.
- [ ] No telemetry by default.
- [ ] No terminal output, command output, secrets, or project contents are uploaded.
- [ ] Sync is explicit and inspectable.
- [ ] Commercial features do not make local reconnect/pane control worse.

---

## Full Validation Matrix

Run before claiming MVP or release quality.

- [ ] Fresh install, no existing sessions.
- [ ] `nomux` no-session start path.
- [ ] Create workspace.
- [ ] Discover help without prior knowledge.
- [ ] Type normal shell text without triggering NoMux actions.
- [ ] Open shell pane from visible UI.
- [ ] Split pane from visible UI.
- [ ] Rename pane.
- [ ] Close idle pane.
- [ ] Attempt to close running pane.
- [ ] Detach from visible UI.
- [ ] Reconnect by running `nomux`.
- [ ] Start detached monitor workspace.
- [ ] Close terminal and reconnect.
- [ ] SSH reconnect after disconnect.
- [ ] Duplicate workspace name attempt.
- [ ] Stale metadata after external backend kill.
- [ ] Missing project directory.
- [ ] Attached elsewhere.
- [ ] Invalid config file.
- [ ] Missing backend binary.
- [ ] Small terminal size.
- [ ] `NO_COLOR=1`.
- [ ] ASCII fallback.
- [ ] Preferred control entry unavailable.
- [ ] Run inside existing `tmux`.
- [ ] Run inside existing Zellij.
- [ ] Mouse click focuses panes where supported.
- [ ] Mouse border drag resizes panes where supported.
- [ ] Mouse wheel behavior is understandable in shell, `less`, and `nvim`.
- [ ] Mouse copy fallback is documented and usable.
- [ ] F12 mouse toggle recovers normal terminal selection.
- [ ] `nvim` inside pane.
- [ ] `less` inside pane.
- [ ] `htop` inside pane.
- [ ] REPL inside pane.
- [ ] AI CLI inside pane.
- [ ] Copy/scrollback fallback documented and usable.
- [ ] Non-interactive command invocation does not hang.

---

## Self-Review

### Spec Coverage

Covered:

- Session lobby and reconnect-first behavior.
- No AI-agent top-level identity.
- Zellij as first backend but gated by feasibility.
- Metadata schema, stale metadata, duplicate names, and backend truth model.
- In-session visible controls.
- NoMux control entry and no global printable-key capture.
- Small terminal, ASCII/no-color, mouse optional, nested mux handling.
- `doctor`, install/backend ownership, recovery, and privacy.
- Logical phases with advancement gates.

Known intentional deferrals:

- Multiple backend support waits until after MVP.
- Desktop/web/mobile GUI waits until optional commercial/future phase.
- Local daemon waits until a concrete need is proven.

### Open-Item Scan

The active backlog intentionally limits open work to validation that cannot be
completed reliably in a headless/non-attached run. Historical phase checkboxes
are retained for auditability, but current work should be driven from **Active
Implementation Backlog**, `docs/validation-log.md`, and
`scripts/manual/ssh_validation.md`.

### Consistency Check

The plan uses one product model throughout:

- `nomux` opens lobby or reconnect path.
- `NoMux` means the configurable control entry inside a workspace.
- Single-letter actions are menu accelerators, not global key captures.
- Phase 0 proves feasibility.
- Phase 1 builds MVP.
- Phase 1.5 hardens before breadth.
