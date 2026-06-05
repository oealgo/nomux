# Thin Zellij Layer Rewrite Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Reposition and refactor NoMux into a thin beginner-friendly convenience layer above Zellij that keeps the menu/discoverability value while removing confusing workspace/project-first behavior and avoiding duplication of native Zellij managers.

**Architecture:** Zellij remains the source of truth for sessions, panes, tabs, layouts, mouse behavior, and advanced managers. NoMux keeps a launcher, generated beginner config, small clickable/keyboard menu, safer confirmations, docs, doctor/install checks, and compatibility aliases for old workspace commands. Implementation starts with a Zellij capability matrix, then changes public language, CLI/menu behavior, plugin UI, metadata prominence, installer guidance, and validation.

**Tech Stack:** Rust 2021, `clap`, `serde`, `serde_json`, Zellij CLI/actions/plugins, Zellij app-shell plugin via `zellij-tile`, shell install scripts, Rust integration tests, plugin unit tests, manual attached-terminal validation scripts.

---

## Scope And Sequencing

This plan intentionally does not start by deleting code. The first implementation task builds an ownership matrix from current Zellij capabilities and local `zellij --version` evidence. Only after that matrix exists should tasks remove/demote custom NoMux managers.

Work in this order:

1. Capability inventory and ownership matrix.
2. Documentation and public language.
3. Backend capability/action support.
4. CLI session terminology and compatibility aliases.
5. Menu model and app-shell plugin rewrite.
6. Native Zellij UI/layout defaults.
7. Metadata/workspace manager demotion.
8. Installer/doctor trust improvements.
9. Release validation and dogfood evidence.

## File Structure

- Modify `docs/superpowers/specs/2026-06-05-thin-zellij-layer-rewrite.md`: keep as source spec only when implementation discoveries require spec clarification.
- Create `docs/zellij-ownership-matrix.md`: reviewed native Zellij features, entry points, NoMux decision, version notes, source links.
- Modify `README.md`: beginner-facing landing page, one-command install, `nomux` first-run, "What NoMux adds", "Powered by Zellij", compatibility note.
- Modify `docs/assets/nomux-screenshot.svg`: replace workspace-heavy copy with session/menu language once README positioning is changed.
- Modify `src/backend/zellij.rs`: add native capability helpers and wrappers for Zellij managers/actions.
- Modify `src/backend/mod.rs`: expose backend capability methods if needed by CLI/control executor.
- Modify `src/control/actions.rs`: add thin wrapper actions for native managers and session commands.
- Modify `src/control/executor.rs`: dispatch new actions through Zellij native actions with clear unsupported-version errors.
- Modify `src/control/menu.rs`: make menu a guide/wrapper, rename workspace-first labels, add native manager items, add honest empty Commands behavior.
- Modify `plugins/nomux-app-shell/src/main.rs`: mirror menu label/action changes in the plugin, remove primary custom workspace/tab manager affordances, keep keyboard/mouse paths.
- Modify `plugins/nomux-app-shell/fixtures/menu-plugin-release.json`: update fixture to new menu model.
- Modify `plugins/nomux-app-shell/README.md`: update plugin positioning and dispatch matrix.
- Modify `src/cli.rs`: update public wording, command help, `nomux sessions` behavior, compatibility messages for `nomux workspaces`.
- Modify `src/commands/workspace.rs`: reduce workspace manager prominence, preserve aliases and metadata migration behavior.
- Modify `src/commands/doctor.rs`: report Zellij version/capabilities and install/plugin state clearly.
- Modify `install.sh`: improve missing-Zellij guidance and optional `--with-zellij` planning gate only if implemented.
- Modify `docs/dogfood-matrix.md` and `docs/validation-log.md`: record capability scrape, attached-terminal results, install checks.
- Modify tests:
  - `tests/zellij_parse.rs`
  - `tests/control_actions.rs`
  - `tests/control_executor.rs`
  - `tests/control_menu.rs`
  - `tests/cli_smoke.rs`
  - `tests/manual_validation_scripts.rs`
  - `tests/workspace_commands.rs`
  - `plugins/nomux-app-shell/src/main.rs` unit tests

---

## Task 1: Zellij Capability Inventory And Ownership Matrix

**Files:**
- Create: `docs/zellij-ownership-matrix.md`
- Modify: `docs/validation-log.md`
- Test: `tests/manual_validation_scripts.rs`

- [ ] **Step 1: Write the failing documentation test**

Add this test to `tests/manual_validation_scripts.rs`:

```rust
#[test]
fn zellij_ownership_matrix_records_native_entry_points_and_nomux_decisions() {
    let matrix = fs::read_to_string("docs/zellij-ownership-matrix.md").unwrap();

    assert!(matrix.contains("# Zellij Ownership Matrix"));
    assert!(matrix.contains("Reviewed against Zellij"));
    assert!(matrix.contains("https://zellij.dev/news/remote-sessions-windows-cli/"));
    assert!(matrix.contains("https://zellij.dev/documentation/cli-actions"));
    assert!(matrix.contains("https://zellij.dev/documentation/session-manager-alias.html"));
    assert!(matrix.contains("https://zellij.dev/documentation/status-bar-alias"));

    for feature in [
        "Session manager",
        "Layout manager",
        "Detach",
        "Switch session",
        "Pane split/focus/resize",
        "Tabs",
        "Mouse resize/focus",
        "Watch/share/read-only",
        "NoMux menu",
        "NoMux metadata",
    ] {
        assert!(matrix.contains(feature), "missing feature row: {feature}");
    }

    for decision in ["Native", "Wrap", "NoMux-owned", "Remove/demote"] {
        assert!(matrix.contains(decision), "missing decision: {decision}");
    }
}
```

- [ ] **Step 2: Run the test and verify it fails**

Run:

```bash
cargo test --test manual_validation_scripts zellij_ownership_matrix_records_native_entry_points_and_nomux_decisions
```

Expected: fail because `docs/zellij-ownership-matrix.md` does not exist.

- [ ] **Step 3: Create the ownership matrix**

Create `docs/zellij-ownership-matrix.md` with this structure:

```markdown
# Zellij Ownership Matrix

Reviewed against Zellij: `<local zellij --version output>`
Review date: 2026-06-05

Official sources:

- Zellij 0.44 release: https://zellij.dev/news/remote-sessions-windows-cli/
- CLI actions: https://zellij.dev/documentation/cli-actions
- CLI control: https://zellij.dev/documentation/controlling-zellij-through-cli.html
- Session manager: https://zellij.dev/documentation/session-manager-alias.html
- Status bar: https://zellij.dev/documentation/status-bar-alias
- Plugin aliases: https://zellij.dev/documentation/plugin-aliases.html
- Layouts: https://zellij.dev/documentation/layouts.html

| Feature | Native Zellij entry point | Mouse-capable | Beginner discoverability | NoMux decision | Version notes |
|---|---|---:|---|---|---|
| Session manager | `zellij:session-manager`, `Ctrl o` then `w` | Partial | Medium | Wrap | Prefer native manager over custom workspace manager. |
| Layout manager | `Ctrl o` then `l`, layout manager plugin | Partial | Medium | Wrap | Zellij 0.44 adds layout manager; NoMux should not build an advanced layout UI. |
| Detach | `zellij action detach`, native keybindings | No | Medium | Wrap | Remove stale unsupported wording. |
| Switch session | `zellij action switch-session <name>` | No | Low | Wrap | Use for menu/session shortcuts where available. |
| Pane split/focus/resize | `new-pane`, `move-focus`, `resize`, `toggle-fullscreen` | Yes for native resize/focus | Medium | Wrap | NoMux may expose plain-language menu labels. |
| Tabs | native tab bar, `new-tab`, `go-to-next-tab`, `rename-tab`, `list-tabs` | Partial | Medium | Wrap | Native tab bar owns visibility. NoMux should not replace it. |
| Mouse resize/focus | native mouse mode | Yes | Medium | Native | NoMux config/doctor may help, but Zellij owns behavior. |
| Watch/share/read-only | `zellij watch`, web/share flows | No | Low | Link/wrap later | Not MVP menu unless clearly useful. |
| NoMux menu | app-shell plugin, `Alt+M`, click hotspots | Yes when plugin active | High | NoMux-owned | Only as thin guide/wrapper. |
| NoMux metadata | local metadata files | No | N/A | Remove/demote | Keep only for friendly names, last-used, cleanup, migration. |
```

Then append a short note to `docs/validation-log.md`:

```markdown
## 2026-06-05 Zellij Ownership Matrix

- Captured local `zellij --version`: `<version>`.
- Reviewed official Zellij docs listed in `docs/zellij-ownership-matrix.md`.
- Decision: NoMux wraps native managers/actions and owns only launcher, menu,
  safety prompts, docs, doctor/install, and optional saved commands/prompts.
```

- [ ] **Step 4: Run the test and verify it passes**

Run:

```bash
cargo test --test manual_validation_scripts zellij_ownership_matrix_records_native_entry_points_and_nomux_decisions
```

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add docs/zellij-ownership-matrix.md docs/validation-log.md tests/manual_validation_scripts.rs
git commit -m "docs: record zellij ownership matrix"
```

---

## Task 2: README And Public Documentation Rewrite

**Files:**
- Modify: `README.md`
- Modify: `docs/assets/nomux-screenshot.svg`
- Modify: `tests/manual_validation_scripts.rs`

- [ ] **Step 1: Write failing README positioning tests**

Add this test to `tests/manual_validation_scripts.rs`:

```rust
#[test]
fn readme_positions_nomux_as_thin_beginner_layer() {
    let readme = fs::read_to_string("README.md").unwrap();

    let headline = "beginner-friendly terminal session manager";
    let powered = "built as a convenience layer on top of Zellij";
    let adds = "What NoMux Adds";
    let zellij_owns = "What Zellij Still Owns";
    let compatibility = "Compatibility Note";

    assert!(readme.contains(headline));
    assert!(readme.contains(powered));
    assert!(readme.contains(adds));
    assert!(readme.contains(zellij_owns));
    assert!(readme.contains(compatibility));
    assert!(readme.contains("NoMux is not a new terminal multiplexer engine."));
    assert!(readme.contains("nomux workspaces"));
    assert!(readme.contains("kept as a compatibility alias"));

    let cargo_index = readme.find("Cargo").unwrap_or(usize::MAX);
    let quick_start_index = readme.find("## Quick Start").expect("quick start section");
    assert!(quick_start_index < cargo_index, "source-build details must not lead the README");
}
```

Add this screenshot copy test:

```rust
#[test]
fn screenshot_copy_uses_sessions_not_workspaces_as_primary_term() {
    let svg = fs::read_to_string("docs/assets/nomux-screenshot.svg").unwrap();
    assert!(svg.contains("sessions"));
    assert!(!svg.contains("terminal workspace screenshot"));
    assert!(!svg.contains("Reconnect to what is already alive, or start a new workspace."));
}
```

- [ ] **Step 2: Run tests and verify they fail**

Run:

```bash
cargo test --test manual_validation_scripts readme_positions_nomux_as_thin_beginner_layer
cargo test --test manual_validation_scripts screenshot_copy_uses_sessions_not_workspaces_as_primary_term
```

Expected: fail until README and screenshot text are rewritten.

- [ ] **Step 3: Rewrite README structure**

Update `README.md` so the early sections follow this order:

```markdown
# NoMux

**NoMux is a beginner-friendly terminal session manager: persistent panes,
tabs, reconnects, and visible controls without the secret-handshake shortcuts.**

If you have ever left a dev server, log tail, test run, SSH shell, REPL, or AI
coding tool running somewhere and then had to remember how to get back to it,
NoMux is for you.

NoMux is built as a convenience layer on top of Zellij. Zellij provides the
terminal multiplexer engine; NoMux adds friendlier launch, visible controls,
safer prompts, and onboarding.

![NoMux terminal session screenshot](docs/assets/nomux-screenshot.svg)

## Install
...

## Quick Start
...

## What NoMux Adds

- One command to start or reconnect: `nomux`.
- Beginner-friendly visible menu and F-key hints.
- Safer wording for leaving, closing panes, killing sessions, and cleanup.
- `nomux doctor` for setup checks.
- Optional saved commands and prompts when configured.

## What Zellij Still Owns

NoMux is not a new terminal multiplexer engine. Zellij owns the actual session
runtime, panes, tabs, layouts, mouse resize/focus behavior, session manager,
layout manager, resurrection, remote/watch/share features, and low-level CLI
actions.

## Compatibility Note

Older NoMux builds used the word `workspace` for managed sessions. Commands
such as `nomux workspaces` are kept as a compatibility alias while the public
language moves toward sessions and native Zellij managers.
```

Keep advanced sections, but move metadata/schema/source-build details below the user workflow.

- [ ] **Step 4: Update screenshot text**

Change `docs/assets/nomux-screenshot.svg` copy to use session/menu language. Replace title/description and visible text like:

```xml
<title id="title">NoMux terminal session screenshot</title>
<desc id="desc">A terminal window showing NoMux sessions, reconnect commands, and visible menu actions.</desc>
```

Replace prominent "workspace" wording in the image with "session" wording. Do not remove every compatibility mention if the screenshot intentionally shows a `nomux workspaces` alias, but do not make workspace the primary term.

- [ ] **Step 5: Run tests and verify they pass**

Run:

```bash
cargo test --test manual_validation_scripts readme_positions_nomux_as_thin_beginner_layer
cargo test --test manual_validation_scripts screenshot_copy_uses_sessions_not_workspaces_as_primary_term
```

Expected: pass.

- [ ] **Step 6: Commit**

```bash
git add README.md docs/assets/nomux-screenshot.svg tests/manual_validation_scripts.rs
git commit -m "docs: position nomux as thin zellij layer"
```

---

## Task 3: Zellij Native Capability And Action Wrappers

**Files:**
- Modify: `src/backend/zellij.rs`
- Modify: `src/backend/mod.rs`
- Modify: `tests/zellij_parse.rs`

- [ ] **Step 1: Write failing tests for native capability parsing and detach**

Add to `tests/zellij_parse.rs`:

```rust
use nomux::backend::zellij::{parse_zellij_version, ZellijCapability};

#[test]
fn zellij_version_parser_extracts_semver_components() {
    let version = parse_zellij_version("zellij 0.44.3").unwrap();
    assert_eq!(version.major, 0);
    assert_eq!(version.minor, 44);
    assert_eq!(version.patch, 3);
}

#[test]
fn zellij_version_parser_rejects_unknown_text() {
    assert!(parse_zellij_version("not zellij").is_none());
}

#[test]
fn zellij_044_reports_new_native_capabilities() {
    let version = parse_zellij_version("zellij 0.44.0").unwrap();
    assert!(version.supports(ZellijCapability::ActionDetach));
    assert!(version.supports(ZellijCapability::ActionSwitchSession));
    assert!(version.supports(ZellijCapability::ActionListTabs));
    assert!(version.supports(ZellijCapability::LayoutManager));
    assert!(version.supports(ZellijCapability::MouseResize));
}

#[test]
fn zellij_043_keeps_layout_manager_version_gated() {
    let version = parse_zellij_version("zellij 0.43.1").unwrap();
    assert!(!version.supports(ZellijCapability::LayoutManager));
    assert!(!version.supports(ZellijCapability::MouseResize));
}
```

- [ ] **Step 2: Run tests and verify they fail**

Run:

```bash
cargo test --test zellij_parse zellij_version_parser_extracts_semver_components
cargo test --test zellij_parse zellij_044_reports_new_native_capabilities
```

Expected: fail because parser/capability types do not exist.

- [ ] **Step 3: Add capability types and parser**

Add to `src/backend/zellij.rs` near the top:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZellijVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZellijCapability {
    ActionDetach,
    ActionSwitchSession,
    ActionListTabs,
    LayoutManager,
    MouseResize,
}

impl ZellijVersion {
    pub fn supports(self, capability: ZellijCapability) -> bool {
        match capability {
            ZellijCapability::ActionDetach
            | ZellijCapability::ActionSwitchSession
            | ZellijCapability::ActionListTabs => self.at_least(0, 44, 0),
            ZellijCapability::LayoutManager | ZellijCapability::MouseResize => {
                self.at_least(0, 44, 0)
            }
        }
    }

    fn at_least(self, major: u32, minor: u32, patch: u32) -> bool {
        (self.major, self.minor, self.patch) >= (major, minor, patch)
    }
}

pub fn parse_zellij_version(output: &str) -> Option<ZellijVersion> {
    let version = output.trim().strip_prefix("zellij ")?;
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts
        .next()
        .and_then(|value| value.split_whitespace().next())
        .and_then(|value| value.parse().ok())?;
    Some(ZellijVersion {
        major,
        minor,
        patch,
    })
}
```

Update `ZellijBackend::version()` to return the same string as today. Add:

```rust
pub fn parsed_version(&self) -> anyhow::Result<Option<ZellijVersion>> {
    Ok(parse_zellij_version(&self.version()?))
}

pub fn supports(&self, capability: ZellijCapability) -> anyhow::Result<bool> {
    Ok(self
        .parsed_version()?
        .map(|version| version.supports(capability))
        .unwrap_or(false))
}
```

- [ ] **Step 4: Implement native detach wrapper**

Replace `detach_current_client` in `src/backend/zellij.rs`:

```rust
pub fn detach_current_client(&self, _session: &str) -> anyhow::Result<()> {
    let status = self.command().args(["action", "detach"]).status()?;
    if !status.success() {
        anyhow::bail!(
            "zellij action detach exited with {status}; if this Zellij version does not support action detach, use the native detach keybinding"
        );
    }
    Ok(())
}
```

- [ ] **Step 5: Run tests and verify they pass**

Run:

```bash
cargo test --test zellij_parse zellij_version_parser_extracts_semver_components
cargo test --test zellij_parse zellij_version_parser_rejects_unknown_text
cargo test --test zellij_parse zellij_044_reports_new_native_capabilities
cargo test --test zellij_parse zellij_043_keeps_layout_manager_version_gated
cargo test --test control_executor detach
```

Expected: pass. If existing detach tests expect unsupported wording, update them to expect the native `zellij action detach` call or the new fallback error text.

- [ ] **Step 6: Commit**

```bash
git add src/backend/zellij.rs src/backend/mod.rs tests/zellij_parse.rs tests/control_executor.rs
git commit -m "feat: recognize native zellij capabilities"
```

---

## Task 4: CLI Session Language And Compatibility Aliases

**Files:**
- Modify: `src/cli.rs`
- Modify: `src/commands/workspace.rs`
- Modify: `tests/cli_smoke.rs`
- Modify: `tests/workspace_commands.rs`

- [ ] **Step 1: Write failing CLI wording tests**

Add or update tests in `tests/cli_smoke.rs`:

```rust
#[test]
fn help_uses_sessions_as_primary_term_and_marks_workspaces_compatibility() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(contains("Friendly terminal sessions"))
        .stdout(contains("workspaces").not());

    let mut workspaces = Command::cargo_bin("nomux").unwrap();
    workspaces
        .args(["help", "workspaces"])
        .assert()
        .success()
        .stdout(contains("compatibility"))
        .stdout(contains("Use `nomux sessions` for the primary session view"));
}

#[test]
fn sessions_help_mentions_native_zellij_session_manager() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["help", "sessions"])
        .assert()
        .success()
        .stdout(contains("Zellij session manager"))
        .stdout(contains("NoMux metadata is only a friendly annotation"));
}
```

- [ ] **Step 2: Run tests and verify they fail**

Run:

```bash
cargo test --test cli_smoke help_uses_sessions_as_primary_term_and_marks_workspaces_compatibility
cargo test --test cli_smoke sessions_help_mentions_native_zellij_session_manager
```

Expected: fail until CLI/help text changes.

- [ ] **Step 3: Update clap about and help text**

In `src/cli.rs`, change the `about` string:

```rust
about = "Friendly terminal sessions without mux pain",
```

Update help topic rendering so:

- `nomux help sessions` explains sessions, native Zellij manager, and NoMux metadata.
- `nomux help workspaces` exists only as compatibility help.
- `nomux workspaces` output starts with a compatibility line such as:

```text
Compatibility: `nomux workspaces` shows NoMux-managed session metadata. Prefer `nomux sessions` or Zellij's native session manager for day-to-day session switching.
```

- [ ] **Step 4: Keep old commands working**

Do not remove `Command::Workspaces`. Keep it as an alias path that calls the same manager/report functions. If any printed text says "workspace manager" in primary output, change it to "session metadata view" or "compatibility session view".

- [ ] **Step 5: Run tests and verify they pass**

Run:

```bash
cargo test --test cli_smoke help_uses_sessions_as_primary_term_and_marks_workspaces_compatibility
cargo test --test cli_smoke sessions_help_mentions_native_zellij_session_manager
cargo test --test workspace_commands
```

Expected: pass with old behavior still available through compatibility commands.

- [ ] **Step 6: Commit**

```bash
git add src/cli.rs src/commands/workspace.rs tests/cli_smoke.rs tests/workspace_commands.rs
git commit -m "refactor: make sessions the primary cli language"
```

---

## Task 5: Shared Menu Model Becomes Thin Zellij Guide

**Files:**
- Modify: `src/control/actions.rs`
- Modify: `src/control/menu.rs`
- Modify: `src/control/executor.rs`
- Modify: `tests/control_menu.rs`
- Modify: `tests/control_actions.rs`
- Modify: `tests/control_executor.rs`

- [ ] **Step 1: Write failing menu model tests**

Add to `tests/control_menu.rs`:

```rust
#[test]
fn session_menu_prefers_native_zellij_sessions_over_workspaces() {
    let menu = default_menu_bar();
    let session = menu.category("Session").unwrap();

    assert!(session.item("Zellij Sessions...").is_some());
    assert!(session.item("New Session").is_some());
    assert!(session.item("Leave Running").is_some());
    assert!(session.item("Kill Session...").is_some());
    assert!(session.item("Workspaces...").is_none());
    assert!(session.item("New Workspace...").is_none());
    assert!(session.item("Kill Workspace...").is_none());
}

#[test]
fn layout_menu_prefers_native_layout_manager() {
    let menu = default_menu_bar();
    let layout = menu.category("Layout").unwrap();

    assert!(layout.item("Zellij Layouts...").is_some());
    assert!(layout.item("2 Columns").is_some());
    assert!(layout.item("2 Rows").is_some());
    assert!(layout.item("2x2 Grid").is_some());
}

#[test]
fn commands_menu_has_honest_empty_state_without_configured_commands() {
    let menu = default_menu_bar();
    let commands = menu.category("Commands").unwrap();

    assert!(commands.item("No saved commands configured").is_some());
    assert!(commands.item("Saved Commands").is_none());
}
```

Add to `tests/control_actions.rs`:

```rust
#[test]
fn native_manager_actions_have_plain_language_labels() {
    assert_eq!(Action::OpenNativeSessionManager.label(), "Zellij Sessions");
    assert_eq!(Action::OpenNativeLayoutManager.label(), "Zellij Layouts");
}
```

- [ ] **Step 2: Run tests and verify they fail**

Run:

```bash
cargo test --test control_menu session_menu_prefers_native_zellij_sessions_over_workspaces
cargo test --test control_menu commands_menu_has_honest_empty_state_without_configured_commands
cargo test --test control_actions native_manager_actions_have_plain_language_labels
```

Expected: fail until actions/menu are changed.

- [ ] **Step 3: Add native manager actions**

In `src/control/actions.rs`, add variants:

```rust
OpenNativeSessionManager,
OpenNativeLayoutManager,
```

Update label/description helpers to include:

```rust
Action::OpenNativeSessionManager => "Zellij Sessions",
Action::OpenNativeLayoutManager => "Zellij Layouts",
```

Descriptions:

```rust
"Open Zellij's native session manager"
"Open Zellij's native layout manager"
```

- [ ] **Step 4: Dispatch native manager actions**

In `src/control/executor.rs`, add executor branches:

```rust
Action::OpenNativeSessionManager => {
    backend.open_native_session_manager(session)?;
    Ok(ActionOutcome::Message("Opened Zellij session manager.".to_string()))
}
Action::OpenNativeLayoutManager => {
    backend.open_native_layout_manager(session)?;
    Ok(ActionOutcome::Message("Opened Zellij layout manager.".to_string()))
}
```

Add matching backend trait methods in `src/backend/mod.rs` and implementation methods in `src/backend/zellij.rs`:

```rust
pub fn open_native_session_manager(&self, _session: &str) -> anyhow::Result<()> {
    let status = self
        .command()
        .args(["action", "launch-or-focus-plugin", "zellij:session-manager"])
        .status()?;
    if !status.success() {
        anyhow::bail!("zellij session manager could not be opened with launch-or-focus-plugin; use Ctrl-o then w in Zellij");
    }
    Ok(())
}

pub fn open_native_layout_manager(&self, _session: &str) -> anyhow::Result<()> {
    let status = self
        .command()
        .args(["action", "launch-or-focus-plugin", "zellij:layout-manager"])
        .status()?;
    if !status.success() {
        anyhow::bail!("zellij layout manager could not be opened with launch-or-focus-plugin; use Ctrl-o then l in Zellij if your Zellij version supports it");
    }
    Ok(())
}
```

If local Zellij proves a different plugin URL or action syntax in Task 1, use the verified syntax and update the matrix.

- [ ] **Step 5: Rewrite shared menu**

In `src/control/menu.rs`:

- Replace `Workspaces...` with `Zellij Sessions...` and `MenuAction::Control(Action::OpenNativeSessionManager)`.
- Replace `New Workspace...` with `New Session`.
- Replace `Kill Workspace...` with `Kill Session...`.
- Add `Zellij Layouts...` as the first Layout menu item with `Action::OpenNativeLayoutManager`.
- In `commands_menu`, when both `user_entries` and `saved_prompts` are empty, return one disabled item:

```rust
item_disabled("No saved commands configured", "Add [[menu_entries]] or [[saved_prompts]] in config")
```

Add helper:

```rust
fn item_disabled(label: &'static str, reason: &'static str) -> MenuItem {
    MenuItem {
        label: label.to_string(),
        shortcut: None,
        palette_query: None,
        action: None,
        danger: DangerLevel::Safe,
        disabled_reason: Some(reason),
    }
}
```

- [ ] **Step 6: Run tests and verify they pass**

Run:

```bash
cargo test --test control_menu
cargo test --test control_actions
cargo test --test control_executor
```

Expected: pass after updating expected menu labels and executor mock calls.

- [ ] **Step 7: Commit**

```bash
git add src/backend/mod.rs src/backend/zellij.rs src/control/actions.rs src/control/executor.rs src/control/menu.rs tests/control_actions.rs tests/control_executor.rs tests/control_menu.rs
git commit -m "feat: make menu wrap native zellij tools"
```

---

## Task 6: App-Shell Plugin Mirrors Thin Menu

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`
- Modify: `plugins/nomux-app-shell/fixtures/menu-plugin-release.json`
- Modify: `plugins/nomux-app-shell/README.md`

- [ ] **Step 1: Write failing plugin tests**

In `plugins/nomux-app-shell/src/main.rs`, update/add tests:

```rust
#[test]
fn session_menu_uses_session_language_and_native_manager() {
    let mut plugin = NomuxAppShell::default();
    plugin.category = CATEGORIES
        .iter()
        .position(|category| *category == Category::Session)
        .unwrap();
    plugin.mode = Mode::MenuOpen;

    let line = plugin.items_line();
    assert!(line.contains("Zellij Sessions..."));
    assert!(line.contains("New Session"));
    assert!(line.contains("Leave running"));
    assert!(line.contains("Kill session"));
    assert!(!line.contains("Workspaces..."));
    assert!(!line.contains("workspace"));
}

#[test]
fn commands_menu_empty_state_is_not_clickable_action() {
    let mut plugin = NomuxAppShell::default();
    plugin.category = CATEGORIES
        .iter()
        .position(|category| *category == Category::Commands)
        .unwrap();
    plugin.mode = Mode::MenuOpen;

    let line = plugin.items_line();
    assert!(line.contains("No saved commands configured"));
}

#[test]
fn layout_menu_starts_with_native_zellij_layouts() {
    let mut plugin = NomuxAppShell::default();
    plugin.category = CATEGORIES
        .iter()
        .position(|category| *category == Category::Layout)
        .unwrap();
    plugin.mode = Mode::MenuOpen;

    assert!(plugin.items_line().contains("Zellij Layouts..."));
}
```

- [ ] **Step 2: Run plugin tests and verify they fail**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml session_menu_uses_session_language_and_native_manager
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml commands_menu_empty_state_is_not_clickable_action
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml layout_menu_starts_with_native_zellij_layouts
```

Expected: fail until plugin menu changes.

- [ ] **Step 3: Update plugin labels and actions**

In `plugins/nomux-app-shell/src/main.rs`:

- Rename `MenuAction::AttachSwitchHint` to `OpenNativeSessionManager`.
- Rename `MenuAction::NewWorkspace` to `NewSession`.
- Rename `MenuAction::KillWorkspaceConfirm` to `KillSessionConfirm`.
- Add `MenuAction::OpenNativeLayoutManager`.
- Update `Category::Session.items()` labels:

```rust
MenuItem { label: "Zellij Sessions...", key: "", action: MenuAction::OpenNativeSessionManager }
MenuItem { label: "New Session", key: "", action: MenuAction::NewSession }
MenuItem { label: "Leave running", key: "F10", action: MenuAction::Detach }
MenuItem { label: "Kill session", key: "", action: MenuAction::KillSessionConfirm }
```

- Add first Layout item:

```rust
MenuItem { label: "Zellij Layouts...", key: "", action: MenuAction::OpenNativeLayoutManager }
```

- In dispatch code:
  - `OpenNativeSessionManager` should run `zellij action launch-or-focus-plugin zellij:session-manager` or the verified command from Task 1.
  - `OpenNativeLayoutManager` should run `zellij action launch-or-focus-plugin zellij:layout-manager` or the verified command from Task 1.
  - `NewSession` may keep the existing `nomux new --detach` bridge during this rewrite, but status text must say "session", not "workspace".
  - `KillSessionConfirm` may keep existing `nomux kill <current> --yes` bridge, but status text must say "session".

- [ ] **Step 4: Remove primary custom manager affordances**

Keep existing large session metadata manager only as fallback/compatibility:

- Do not show `Workspaces...` in the top menu.
- If there is a compatibility path, label it `NoMux metadata...` in Help or diagnostics, not in primary Session menu.
- Keep tab indicator only if it does not hide native tab bar. If Task 6 validation shows native Zellij tab bar is visible and sufficient, remove click-to-open custom tab manager from the primary menu path and document it as deprecated.

- [ ] **Step 5: Update plugin fixture and README**

Update `plugins/nomux-app-shell/fixtures/menu-plugin-release.json` to include:

```json
{
  "label": "Zellij Sessions...",
  "action": {"type": "control", "name": "open_native_session_manager"}
}
```

Update `plugins/nomux-app-shell/README.md` dispatch matrix rows:

```markdown
| Session -> Zellij Sessions... | opens native Zellij session manager | RunCommands | if unsupported, show Ctrl-o then w fallback | Opened Zellij session manager |
| Layout -> Zellij Layouts... | opens native Zellij layout manager | RunCommands | if unsupported, show Ctrl-o then l fallback | Opened Zellij layout manager |
```

Remove primary rows that advertise `Session -> Workspaces...` as the main flow.

- [ ] **Step 6: Run plugin tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo clippy --manifest-path plugins/nomux-app-shell/Cargo.toml --all-targets -- -D warnings
```

Expected: pass.

- [ ] **Step 7: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs plugins/nomux-app-shell/fixtures/menu-plugin-release.json plugins/nomux-app-shell/README.md
git commit -m "feat: align app shell with native zellij tools"
```

---

## Task 7: Native Zellij UI Visible By Default

**Files:**
- Modify: `src/layouts.rs`
- Modify: `tests/layout_contract.rs`
- Modify: `tests/layout_resolution.rs`
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Write failing layout tests**

Add to `tests/layout_contract.rs`:

```rust
#[test]
fn generated_layout_keeps_native_zellij_tab_and_status_bars() {
    let layout = render_builtin_layout_for_test("simple");
    assert!(layout.contains("zellij:tab-bar") || layout.contains("tab-bar"));
    assert!(layout.contains("zellij:status-bar") || layout.contains("status-bar"));
    assert!(layout.contains("nomux_app_shell.wasm"));
}
```

If there is no existing `render_builtin_layout_for_test`, use the repo's existing layout materialization helper from nearby tests rather than adding a broad new API.

- [ ] **Step 2: Run test and verify it fails if native bars are missing**

Run:

```bash
cargo test --test layout_contract generated_layout_keeps_native_zellij_tab_and_status_bars
```

Expected: fail if generated layouts hide native bars.

- [ ] **Step 3: Update generated layouts**

In `src/layouts.rs`, ensure NoMux-created layouts include:

```kdl
pane size=1 borderless=true {
    plugin location="zellij:tab-bar"
}
```

and:

```kdl
pane size=2 borderless=true {
    plugin location="zellij:status-bar"
}
```

Place NoMux app shell so it does not replace the native status bar. If available space is too tight, keep the NoMux plugin to one row and leave native status bar intact.

- [ ] **Step 4: Update validation log**

Append to `docs/validation-log.md`:

```markdown
## 2026-06-05 Native Zellij Bars Contract

- Generated NoMux layouts include native Zellij tab/status bars by default.
- NoMux app shell is a guide/menu layer, not the primary tab/status renderer.
- Attached-terminal validation still required for exact visual layout.
```

- [ ] **Step 5: Run layout tests**

Run:

```bash
cargo test --test layout_contract
cargo test --test layout_resolution
```

Expected: pass.

- [ ] **Step 6: Commit**

```bash
git add src/layouts.rs tests/layout_contract.rs tests/layout_resolution.rs docs/validation-log.md
git commit -m "refactor: keep native zellij bars visible"
```

---

## Task 8: Demote Workspace Manager And Preserve Compatibility

**Files:**
- Modify: `src/commands/workspace.rs`
- Modify: `src/control/session_picker.rs`
- Modify: `src/cli.rs`
- Modify: `tests/session_picker.rs`
- Modify: `tests/workspace_commands.rs`
- Modify: `tests/cli_smoke.rs`

- [ ] **Step 1: Write failing compatibility tests**

Add to `tests/cli_smoke.rs`:

```rust
#[test]
fn workspaces_command_is_clearly_compatibility_metadata_view() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .args(["workspaces"])
        .assert()
        .success()
        .stdout(contains("Compatibility"))
        .stdout(contains("session metadata"))
        .stdout(contains("Zellij session manager"));
}
```

Add to `tests/workspace_commands.rs`:

```rust
#[test]
fn metadata_summary_does_not_claim_stale_panes_are_live_state() {
    let row = session_summary_with_stale_metadata_for_test("dev", Some("shell, server"));
    assert_eq!(row.state_label(), "stale metadata");
    assert!(row.detail_text().contains("last known panes"));
    assert!(!row.detail_text().contains("running panes"));
}
```

If helper names differ, implement small test helpers in the test file using existing `WorkspaceMetadata` fixtures.

- [ ] **Step 2: Run tests and verify they fail**

Run:

```bash
cargo test --test cli_smoke workspaces_command_is_clearly_compatibility_metadata_view
cargo test --test workspace_commands metadata_summary_does_not_claim_stale_panes_are_live_state
```

Expected: fail until wording changes.

- [ ] **Step 3: Change primary labels**

In `src/commands/workspace.rs` and `src/control/session_picker.rs`:

- Change UI title from `NoMux Workspaces` to `NoMux Session Metadata`.
- Add subtitle:

```text
Compatibility view: Zellij owns live sessions. NoMux metadata adds friendly names, last-used order, and cleanup hints.
```

- For stale metadata rows, label pane summary as `Last known panes:` rather than implying live panes.
- For unmanaged Zellij sessions, explain they are native backend sessions rather than "unmanaged workspaces".

- [ ] **Step 4: Preserve old commands**

Keep these working:

```bash
nomux workspaces
nomux workspaces switch <name>
nomux workspaces cleanup-stale --yes
nomux workspaces kill <name> --yes
nomux workspaces kill-others --yes
```

Add compatibility messaging, but do not remove behavior.

- [ ] **Step 5: Run tests**

Run:

```bash
cargo test --test cli_smoke workspaces_command_is_clearly_compatibility_metadata_view
cargo test --test workspace_commands
cargo test --test session_picker
```

Expected: pass.

- [ ] **Step 6: Commit**

```bash
git add src/commands/workspace.rs src/control/session_picker.rs src/cli.rs tests/session_picker.rs tests/workspace_commands.rs tests/cli_smoke.rs
git commit -m "refactor: demote workspace manager to metadata view"
```

---

## Task 9: Doctor And Installer Trust Improvements

**Files:**
- Modify: `src/commands/doctor.rs`
- Modify: `install.sh`
- Modify: `README.md`
- Modify: `tests/cli_smoke.rs`
- Modify: `tests/manual_validation_scripts.rs`

- [ ] **Step 1: Write failing doctor/install tests**

Add to `tests/cli_smoke.rs`:

```rust
#[test]
fn doctor_reports_zellij_capabilities_and_no_silent_backend_install() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_version("zellij 0.44.3");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .arg("doctor")
        .assert()
        .success()
        .stdout(contains("Zellij version: zellij 0.44.3"))
        .stdout(contains("native detach: available"))
        .stdout(contains("native session manager: available"))
        .stdout(contains("native layout manager: available"))
        .stdout(contains("NoMux does not silently install or replace Zellij"));
}
```

Add to `tests/manual_validation_scripts.rs`:

```rust
#[test]
fn install_script_documents_zellij_dependency_without_silent_install() {
    let script = fs::read_to_string("install.sh").unwrap();
    assert!(script.contains("zellij"));
    assert!(script.contains("NoMux uses Zellij as its terminal session engine"));
    assert!(script.contains("--with-zellij").not());

    let readme = fs::read_to_string("README.md").unwrap();
    assert!(readme.contains("NoMux does not silently install or replace Zellij"));
    assert!(readme.contains("official Zellij install"));
}
```

If `--with-zellij` is intentionally added in this task, change the test to require it to be opt-in and documented:

```rust
assert!(script.contains("--with-zellij"));
assert!(script.contains("explicitly requested"));
```

- [ ] **Step 2: Run tests and verify they fail**

Run:

```bash
cargo test --test cli_smoke doctor_reports_zellij_capabilities_and_no_silent_backend_install
cargo test --test manual_validation_scripts install_script_documents_zellij_dependency_without_silent_install
```

Expected: fail until doctor/install docs change.

- [ ] **Step 3: Update doctor**

In `src/commands/doctor.rs`, use `ZellijBackend::parsed_version()` and capability helpers. Print:

```text
Zellij version: zellij 0.44.3
native detach: available
native session manager: available
native layout manager: available
native mouse resize: available
NoMux does not silently install or replace Zellij.
```

For missing or old Zellij:

```text
Zellij version: unavailable
native layout manager: unknown
Install or update Zellij from official docs: https://zellij.dev/documentation/installation.html
```

- [ ] **Step 4: Update install script guidance**

In `install.sh`, when `zellij` is missing, print:

```sh
echo "NoMux uses Zellij as its terminal session engine."
echo "Zellij was not found on PATH."
echo "Install Zellij from the official docs: https://zellij.dev/documentation/installation.html"
echo "Then run: nomux doctor"
```

Do not silently install Zellij in this task.

- [ ] **Step 5: Update README install section**

Add:

```markdown
NoMux does not silently install or replace Zellij. If Zellij is missing, the
installer and `nomux doctor` point to the official Zellij install path.
```

- [ ] **Step 6: Run tests**

Run:

```bash
cargo test --test cli_smoke doctor_reports_zellij_capabilities_and_no_silent_backend_install
cargo test --test manual_validation_scripts install_script_documents_zellij_dependency_without_silent_install
./install.sh --dry-run
```

Expected: tests pass; dry-run prints NoMux install actions and does not install Zellij.

- [ ] **Step 7: Commit**

```bash
git add src/commands/doctor.rs install.sh README.md tests/cli_smoke.rs tests/manual_validation_scripts.rs
git commit -m "chore: clarify zellij dependency and capabilities"
```

---

## Task 10: Validation Scripts And Dogfood Checklist

**Files:**
- Modify: `scripts/manual/plugin_mouse_probe.md`
- Modify: `scripts/manual/app_shell_e2e_probe.py`
- Modify: `docs/dogfood-matrix.md`
- Modify: `docs/validation-log.md`
- Modify: `tests/manual_validation_scripts.rs`

- [ ] **Step 1: Write failing validation-document tests**

Add to `tests/manual_validation_scripts.rs`:

```rust
#[test]
fn dogfood_matrix_requires_thin_layer_validation_rows() {
    let matrix = fs::read_to_string("docs/dogfood-matrix.md").unwrap();

    for row in [
        "Native Zellij tab/status bars visible",
        "NoMux menu keyboard path",
        "NoMux menu mouse path",
        "Native Zellij session manager launcher",
        "Native Zellij layout manager launcher",
        "Workspace compatibility alias",
        "Missing Zellij guidance",
        "No nested session inside Zellij",
    ] {
        assert!(matrix.contains(row), "missing validation row: {row}");
    }
}

#[test]
fn plugin_mouse_probe_checks_native_bars_and_native_managers() {
    let probe = fs::read_to_string("scripts/manual/plugin_mouse_probe.md").unwrap();
    assert!(probe.contains("native Zellij tab bar is visible"));
    assert!(probe.contains("native Zellij status bar is visible"));
    assert!(probe.contains("click `Session -> Zellij Sessions...`"));
    assert!(probe.contains("click `Layout -> Zellij Layouts...`"));
    assert!(probe.contains("keyboard fallback works without mouse"));
}
```

- [ ] **Step 2: Run tests and verify they fail**

Run:

```bash
cargo test --test manual_validation_scripts dogfood_matrix_requires_thin_layer_validation_rows
cargo test --test manual_validation_scripts plugin_mouse_probe_checks_native_bars_and_native_managers
```

Expected: fail until validation docs are updated.

- [ ] **Step 3: Update dogfood matrix**

Add rows/columns to `docs/dogfood-matrix.md` for:

```markdown
| Thin-layer behavior | Linux terminal | SSH | Nested mux | Small terminal | Evidence |
|---|---|---|---|---|---|
| Native Zellij tab/status bars visible | Not run | Not run | Not run | Not run | Pending validation |
| NoMux menu keyboard path | Not run | Not run | Not run | Not run | Pending validation |
| NoMux menu mouse path | Not run | Not run | Not run | Not run | Pending validation |
| Native Zellij session manager launcher | Not run | Not run | Not run | Not run | Pending validation |
| Native Zellij layout manager launcher | Not run | Not run | Not run | Not run | Pending validation |
| Workspace compatibility alias | Not run | Not run | Not run | Not run | Pending validation |
| Missing Zellij guidance | Not run | Not run | Not run | Not run | Pending validation |
| No nested session inside Zellij | Not run | Not run | Not run | Not run | Pending validation |
```

- [ ] **Step 4: Update mouse/manual probe**

Update `scripts/manual/plugin_mouse_probe.md` checklist:

```markdown
- [ ] Confirm native Zellij tab bar is visible.
- [ ] Confirm native Zellij status bar is visible.
- [ ] Press `Alt+M`; confirm NoMux menu opens.
- [ ] Click `Session -> Zellij Sessions...`; confirm native Zellij session manager opens or a clear fallback message appears.
- [ ] Click `Layout -> Zellij Layouts...`; confirm native Zellij layout manager opens or a clear fallback message appears.
- [ ] Disable mouse or use keyboard only; confirm keyboard fallback works without mouse.
- [ ] Confirm NoMux menu does not hide native tab/session status.
```

- [ ] **Step 5: Update app shell probe expectations**

In `scripts/manual/app_shell_e2e_probe.py`, update string checks from `Workspaces...` to `Zellij Sessions...`, and add expected labels:

```python
required = [
    "Zellij Sessions...",
    "Zellij Layouts...",
    "New Session",
    "Leave running",
    "Kill session",
]
```

- [ ] **Step 6: Run tests**

Run:

```bash
cargo test --test manual_validation_scripts dogfood_matrix_requires_thin_layer_validation_rows
cargo test --test manual_validation_scripts plugin_mouse_probe_checks_native_bars_and_native_managers
python3 scripts/manual/app_shell_e2e_probe.py --self-test
```

Expected: pass.

- [ ] **Step 7: Commit**

```bash
git add scripts/manual/plugin_mouse_probe.md scripts/manual/app_shell_e2e_probe.py docs/dogfood-matrix.md docs/validation-log.md tests/manual_validation_scripts.rs
git commit -m "test: add thin zellij layer validation gates"
```

---

## Task 11: Full Verification, Local Install, And Final Docs Pass

**Files:**
- Modify: `docs/validation-log.md`
- Modify: any files required by failing tests

- [ ] **Step 1: Run full root verification**

Run:

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

Expected: all pass.

- [ ] **Step 2: Run plugin verification**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo clippy --manifest-path plugins/nomux-app-shell/Cargo.toml --all-targets -- -D warnings
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
```

Expected: all pass and release WASM exists at:

```text
plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm
```

- [ ] **Step 3: Run install checks**

Run:

```bash
./install.sh --dry-run
./install.sh --from-source --source-dir . --dry-run
./install.sh --from-source --source-dir .
nomux --version
nomux doctor
```

Expected:

- dry-runs do not mutate state,
- source install succeeds,
- `nomux doctor` reports installed CLI/plugin/Zellij state,
- no output claims NoMux silently installs Zellij.

- [ ] **Step 4: Run focused manual smoke where possible**

Run a bounded real session if the environment supports it:

```bash
NOMUX_HOME=/tmp/nomux-thin-layer-smoke nomux demo
```

Manual checks:

- native Zellij tab bar visible,
- native Zellij status bar visible,
- NoMux menu opens with keyboard,
- NoMux menu click path works in this terminal if mouse events are available,
- Session menu opens native Zellij session manager or shows fallback,
- Layout menu opens native Zellij layout manager or shows fallback,
- F10 leaves session running,
- `nomux` reconnects.

If this environment cannot run the attached-terminal smoke, record why in `docs/validation-log.md`.

- [ ] **Step 5: Update validation log**

Append:

```markdown
## 2026-06-05 Thin Zellij Layer Verification

Commands:

- `cargo fmt --check`: PASS/FAIL
- `cargo test`: PASS/FAIL
- `cargo clippy --all-targets -- -D warnings`: PASS/FAIL
- `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml`: PASS/FAIL
- `cargo clippy --manifest-path plugins/nomux-app-shell/Cargo.toml --all-targets -- -D warnings`: PASS/FAIL
- `cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release`: PASS/FAIL
- `./install.sh --dry-run`: PASS/FAIL
- `./install.sh --from-source --source-dir . --dry-run`: PASS/FAIL
- `./install.sh --from-source --source-dir .`: PASS/FAIL
- `nomux doctor`: PASS/FAIL

Attached-terminal smoke:

- Native Zellij tab/status bars visible: PASS/FAIL/NOT RUN
- NoMux menu keyboard path: PASS/FAIL/NOT RUN
- NoMux menu mouse path: PASS/FAIL/NOT RUN
- Native session manager launcher: PASS/FAIL/NOT RUN
- Native layout manager launcher: PASS/FAIL/NOT RUN
- F10 leave/reconnect: PASS/FAIL/NOT RUN

Notes:

- `<short notes or blocker>`
```

- [ ] **Step 6: Final diff review**

Run:

```bash
git diff --stat
git diff -- README.md docs/zellij-ownership-matrix.md src/control/menu.rs plugins/nomux-app-shell/src/main.rs src/backend/zellij.rs src/commands/doctor.rs
```

Check:

- No primary UI label says `Workspaces...`.
- README leads with sessions, not source build or metadata.
- Zellij is acknowledged but not overemphasized in the headline.
- Native Zellij managers/actions are preferred.
- Workspace commands remain compatible.
- Tests cover new behavior.

- [ ] **Step 7: Commit final verification updates**

```bash
git add docs/validation-log.md docs/dogfood-matrix.md
git commit -m "docs: record thin zellij layer validation"
```

- [ ] **Step 8: Push**

```bash
git status --short
git push origin implement/discoverable-controls-ready
```

Expected: clean or only intentionally uncommitted files; branch pushed.

---

## Self-Review

Spec coverage:

- Zellij capability scrape: Task 1.
- Public beginner language and Zellij acknowledgement: Task 2.
- No project/workspace-first model: Tasks 2, 4, 8.
- Menu retained but made a thin guide: Tasks 5, 6.
- Native Zellij entry points preferred: Tasks 1, 3, 5, 6, 7.
- Native tab/status UI visible: Task 7.
- Metadata simplification and compatibility: Task 8.
- One-command install and trust posture: Task 9.
- Tests and attached-terminal validation: Tasks 10, 11.

Potential gaps and decisions:

- The exact Zellij layout-manager plugin URL/action syntax must be verified in Task 1 before Task 5/6 implementation. The plan names the expected command and requires updating the matrix if local Zellij differs.
- Automatic Zellij installation is intentionally not implemented. The plan documents missing-Zellij guidance and leaves `--with-zellij` as a future explicit opt-in.
- Custom tab manager is not deleted outright in this plan; it is removed/demoted from the primary path after native tab bar visibility is validated.
- `nomux workspaces` is preserved as compatibility to avoid breaking existing metadata/scripts.

Placeholder scan:

- No unresolved planning markers are present.
- Steps that depend on local Zellij syntax explicitly say to use the verified Task 1 syntax and update the matrix.
- Every task has concrete files, test commands, expected results, and commit commands.

Type/name consistency:

- New action names are consistent across tasks: `OpenNativeSessionManager`, `OpenNativeLayoutManager`.
- New labels are consistent: `Zellij Sessions...`, `Zellij Layouts...`, `New Session`, `Kill Session...`.
- Compatibility terminology is consistent: workspace commands remain aliases/metadata views, not the primary model.
