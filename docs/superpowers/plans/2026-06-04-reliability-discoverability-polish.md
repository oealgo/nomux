# Reliability And Discoverability Polish Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make NoMux feel dependable and obvious for everyday users by improving mouse/menu activation, pane targeting, workspace management, conservative tab visibility, first-run/install messaging, demo workspace creation, and validation coverage.

**Architecture:** Keep the current Zellij-backed CLI plus two-row app-shell plugin. Do not add a separate bottom plugin, third tab row, or Midnight Commander-style dropdown system in this phase. Prefer small improvements to the existing app shell, workspace manager, installer docs, and validation scripts.

**Tech Stack:** Rust CLI, Zellij 0.44.x backend actions, `zellij-tile` app-shell plugin compiled to `wasm32-wasip1`, shell installer, Rust integration tests, bounded PTY/Zellij smoke scripts.

---

## Product Intent

NoMux should make terminal multiplexing approachable for people who do not want to memorize hidden tmux/Zellij shortcut languages. The product should feel like a small terminal-native application:

- common actions visible,
- dangerous actions confirmed,
- running/recent/stale workspaces easy to understand,
- tabs and panes discoverable without taking over the terminal,
- mouse helpful where Zellij can support it,
- keyboard shortcuts still present for speed and fallback,
- installation understandable with one command.

The next phase should improve confidence and usability, not add a large new GUI surface.

## Scope

Included:

- One-click mouse activation investigation and best achievable behavior.
- More forgiving pane split/new behavior and clearer status feedback.
- Better workspace manager grouping, refresh, current marking, and bulk actions.
- Conservative tabs improvements: inline numbered tabs only when more than one tab exists.
- Install/readme/doctor clarity for users who do not know Rust/Cargo/Zellij.
- `nomux demo` as a safe demonstration workspace for screenshots and first-run learning.
- Better automated and manual e2e validation for real app-shell paths.

Excluded:

- Separate bottom status plugin.
- A third persistent tab row.
- Dropdown overlay menus.
- Direct "new 2x2 tab" or tab rename flows in this phase.
- Theme/customization system.
- A bundled Zellij binary unless a later release packaging plan proves it is necessary.

## Current Baseline

- `nomux` already has a one-command release installer path in `install.sh` and `README.md`.
- The app-shell plugin renders a two-row top menu/status surface.
- `Split >` and `Split v` are clickable once the plugin receives the click, and split placement was fixed in commit `c654c70`.
- A scripted live test observed that the first click into the app-shell row focused the plugin and the second click activated the hotspot.
- The workspace manager exists as `nomux workspaces` and can be opened from `Session -> Workspaces...`.
- The app shell already keeps row 1 as menu and row 2 as status/actions; inline tabs are intended only when multiple tabs exist.

## File Map

- `plugins/nomux-app-shell/src/main.rs`
  - App-shell state, rendering, mouse handling, keyboard handling, pane and tab actions.
- `plugins/nomux-app-shell/README.md`
  - Plugin behavior and validation notes.
- `src/cli.rs`
  - CLI commands, workspace manager rendering, `nomux demo`, doctor/help text.
- `src/commands/workspace.rs`
  - Workspace metadata, creation, kill, cleanup, attach, reconciliation.
- `src/layouts.rs`
  - Built-in layouts and generated app-shell plugin placement.
- `README.md`
  - User-facing landing page, install, quick start, demo screenshot guidance.
- `install.sh`
  - One-command install behavior and install messaging.
- `tests/cli_smoke.rs`
  - CLI behavior, workspace manager, demo command, installer documentation assertions.
- `tests/workspace_commands.rs`
  - Workspace manager and metadata logic.
- `tests/manual_validation_scripts.rs`
  - Validation script behavior and documentation coverage.
- `scripts/manual/plugin_mouse_probe.md`
  - Human attached-terminal checklist.
- `scripts/manual/plugin_layout_probe.sh`
  - Bounded layout placement probe.
- New: `scripts/manual/app_shell_e2e_probe.py`
  - Bounded PTY/Zellij app-shell smoke for menu rows, split geometry, tabs, and cleanup.
- New or updated: `docs/validation-log.md`
  - Evidence from implementation and validation.

---

# Phase 1: One-Click Mouse Activation And Pane Targeting

## Intent

Clicking visible app-shell controls should behave as close to "one click does the action" as Zellij allows. If Zellij only delivers mouse events to an already-focused plugin pane, NoMux must not pretend otherwise; it should make the focus-first behavior visible and provide keyboard/F-key alternatives.

## Task 1: Prove Whether First-Click Activation Is Possible

**Files:**

- Modify: `scripts/manual/plugin_mouse_probe.md`
- Create: `scripts/manual/app_shell_e2e_probe.py`
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Add a focused/unfocused mouse-delivery checklist**

Add this section to `scripts/manual/plugin_mouse_probe.md`:

```markdown
## App-shell first-click delivery

1. Start a fresh workspace: `nomux new mouse-first-click`.
2. Click inside the shell pane so shell has focus.
3. Click `Split >` once in the app-shell status row.
4. Record whether the first click both focuses the app shell and dispatches split, or only focuses the app shell.
5. If no split happens, click `Split >` a second time.
6. Record whether the second click dispatches split.
7. Run `zellij action list-panes --json --geometry --state --tab --all` and record terminal pane geometry.

Pass criteria:

- Best case: first click dispatches the action.
- Acceptable fallback: first click visibly focuses controls, second click dispatches, and status text explains that controls are focused.
- Failure: first click appears ignored and status gives no useful guidance.
```

- [ ] **Step 2: Create an e2e probe scaffold**

Create `scripts/manual/app_shell_e2e_probe.py` with this shape:

```python
#!/usr/bin/env python3
import argparse
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import time

def run(cmd, env=None, check=True):
    result = subprocess.run(cmd, env=env, text=True, capture_output=True)
    if check and result.returncode != 0:
        raise SystemExit(f"command failed: {' '.join(cmd)}\nSTDOUT:\n{result.stdout}\nSTDERR:\n{result.stderr}")
    return result

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--session", default=f"nomux-app-shell-e2e-{int(time.time())}")
    args = parser.parse_args()
    if args.self_test:
        print("app_shell_e2e_probe verifies app-shell render, mouse split geometry, tab visibility, and cleanup")
        return
    print("Live probe is intentionally bounded and must run in an attached terminal-capable environment.")

if __name__ == "__main__":
    main()
```

- [ ] **Step 3: Add a self-test assertion**

Add to `tests/manual_validation_scripts.rs`:

```rust
#[test]
fn app_shell_e2e_probe_self_test_documents_scope() {
    let output = std::process::Command::new("python3")
        .args(["scripts/manual/app_shell_e2e_probe.py", "--self-test"])
        .output()
        .expect("run app shell e2e self-test");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("app-shell render"));
    assert!(stdout.contains("mouse split geometry"));
    assert!(stdout.contains("tab visibility"));
}
```

- [ ] **Step 4: Run the test**

Run:

```bash
cargo test --test manual_validation_scripts app_shell_e2e_probe_self_test_documents_scope -- --nocapture
```

Expected: Pass after the script exists.

- [ ] **Step 5: Commit**

```bash
git add scripts/manual/app_shell_e2e_probe.py scripts/manual/plugin_mouse_probe.md tests/manual_validation_scripts.rs
git commit -m "test: document app shell e2e mouse probe"
```

## Task 2: Improve Mouse Activation Feedback

**Files:**

- Modify: `plugins/nomux-app-shell/src/main.rs`
- Test: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Write a regression test for app-shell focus guidance**

Add a unit test near the existing mouse tests:

```rust
#[test]
fn first_click_guidance_is_visible_when_controls_are_focused() {
    let mut plugin = NomuxAppShell {
        status: "Controls focused. Click an action again, or use F3/F4/F10.".to_string(),
        ..Default::default()
    };

    let line = plugin.detail_status_text(100);

    assert!(line.contains("Controls focused"));
    assert!(line.contains("F3"));
    assert!(line.contains("F10"));
}
```

- [ ] **Step 2: Run the focused test**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml first_click_guidance_is_visible_when_controls_are_focused -- --nocapture
```

Expected: Pass once the status line preserves the guidance.

- [ ] **Step 3: If live testing proves first-click cannot dispatch, update status on menu focus**

In `handle_mouse`, if Zellij only delivers the click after plugin focus, leave behavior honest. In `handle_key`/mouse paths that open or focus controls, use:

```rust
self.status = "Controls focused. Click an action again, or use F3/F4/F10.".to_string();
```

Do not claim "one click" in docs unless the live probe proves it.

- [ ] **Step 4: If live testing proves first-click can dispatch, keep direct hotspot dispatch**

If the first click reaches `handle_mouse`, no new UX status is needed. Preserve:

```rust
if detail_row_click && matches!(self.mode, Mode::Idle | Mode::HintOpen) {
    let cols = if self.last_cols == 0 { 80 } else { self.last_cols };
    if let Some(hotspot) = self.detail_status_hotspots(cols).into_iter().find(|hotspot| {
        column >= hotspot.start && column < hotspot.end
    }) {
        self.execute_hotspot(hotspot.action);
        return true;
    }
}
```

- [ ] **Step 5: Validate live behavior**

Run the manual probe in a real attached terminal:

```bash
scripts/manual/app_shell_e2e_probe.py --session app-shell-first-click
```

Expected:

- either first click dispatches split,
- or first click focuses controls and status gives a clear second-click / F-key fallback.

- [ ] **Step 6: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs docs/validation-log.md
git commit -m "fix: clarify app shell mouse activation"
```

## Task 3: Make Pane Split/New Feedback More Forgiving

**Files:**

- Modify: `plugins/nomux-app-shell/src/main.rs`
- Test: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Write tests for target selection and messages**

Add tests:

```rust
#[test]
fn split_status_names_target_terminal_without_fkey_fallback_when_dispatched() {
    let mut plugin = NomuxAppShell {
        last_focused_terminal_pane_id: Some(7),
        active_pane_title: Some("server".to_string()),
        ..Default::default()
    };

    plugin.split_pane("right", "F3");

    assert!(plugin.status.contains("Split right"));
    assert!(plugin.status.contains("server"));
    assert!(!plugin.status.contains("If needed"));
}

#[test]
fn split_without_target_tells_user_to_click_terminal_or_use_fkey() {
    let mut plugin = NomuxAppShell::default();

    plugin.split_pane("right", "F3");

    assert!(plugin.status.contains("Click a terminal pane first"));
    assert!(plugin.status.contains("F3"));
}
```

- [ ] **Step 2: Run tests and verify failure**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml split_status_names_target_terminal_without_fkey_fallback_when_dispatched split_without_target_tells_user_to_click_terminal_or_use_fkey -- --nocapture
```

Expected: First test fails until status wording changes.

- [ ] **Step 3: Update status text**

Change `split_pane`:

```rust
let target = self
    .active_pane_title
    .as_deref()
    .filter(|title| !title.trim().is_empty())
    .unwrap_or("focused terminal");
dispatch_split(pane_id, direction);
let label = if direction == "right" { "Split right" } else { "Split down" };
self.hint(&format!("{label}: {target} -> new pane."));
```

For no target:

```rust
self.hint(&format!(
    "Click a terminal pane first, then choose {label}. Keyboard fallback: {shortcut}."
));
```

- [ ] **Step 4: Verify new pane/split commands still use terminal target**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml pane_split_menu_items_target_last_focused_terminal_pane split_new_pane_command_uses_near_current_pane_without_shell_bridge -- --nocapture
```

Expected: Pass.

- [ ] **Step 5: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs
git commit -m "fix: make pane split feedback clearer"
```

---

# Phase 2: Workspace Manager As Control Center

## Intent

When a user has many workspaces, the manager should be the obvious place to switch, clean up, and recover. It should be readable, grouped, and refresh after actions.

## Task 4: Group Workspace Manager Rows By State

**Files:**

- Modify: `src/cli.rs`
- Test: `tests/cli_smoke.rs`

- [ ] **Step 1: Add manager grouping test**

Add:

```rust
#[test]
fn workspaces_manager_groups_running_recent_stale_and_unmanaged_rows() {
    let home = assert_fs::TempDir::new().unwrap();
    let metadata_dir = home.path().join("workspaces");
    std::fs::create_dir_all(&metadata_dir).unwrap();
    write_workspace_metadata(&metadata_dir, "keep", "nomux-keep", "simple");
    write_workspace_metadata(&metadata_dir, "stale-one", "nomux-stale-one", "simple");

    let mut cmd = assert_cmd::Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .args(["workspaces", "--current", "keep"])
        .assert()
        .success()
        .stdout(predicates::str::contains("Running"))
        .stdout(predicates::str::contains("Recovery"))
        .stdout(predicates::str::contains("* keep"))
        .stdout(predicates::str::contains("stale-one"));
}
```

Use the same local metadata helper already used by `workspaces_command_shows_full_manager_with_current_workspace_and_actions`. If that helper is scoped inside another test, first extract it to a private helper in `tests/cli_smoke.rs`:

```rust
fn write_workspace_metadata(metadata_dir: &std::path::Path, name: &str, backend: &str, layout: &str) {
    let metadata = serde_json::json!({
        "schema_version": 1,
        "id": name,
        "display_name": name,
        "backend": "zellij",
        "backend_session": backend,
        "project_path": "/tmp/project",
        "branch": null,
        "layout": layout,
        "created_at": "unix:1",
        "updated_at": "unix:1",
        "panes": []
    });
    std::fs::write(metadata_dir.join(format!("{name}.json")), serde_json::to_vec_pretty(&metadata).unwrap()).unwrap();
}
```

- [ ] **Step 2: Run the failing test**

```bash
cargo test --test cli_smoke workspaces_manager_groups_running_recent_stale_and_unmanaged_rows -- --nocapture
```

Expected: Fail until headings/grouping are added.

- [ ] **Step 3: Implement grouping in `print_workspaces_manager_rows`**

In `src/cli.rs`, group rows by state label:

```rust
let groups = [
    ("Running", vec!["running"]),
    ("Recent / exited", vec!["exited"]),
    ("Recovery", vec!["stale", "unmanaged"]),
];
for (heading, states) in groups {
    let group_rows: Vec<_> = rows
        .iter()
        .filter(|row| states.contains(&row.state.as_str()))
        .collect();
    if group_rows.is_empty() {
        continue;
    }
    println!();
    println!("{heading}");
    for row in group_rows {
        print_workspace_manager_row(row, current);
    }
}
```

Keep existing exact command lines for switch/kill/cleanup visible under each row.

- [ ] **Step 4: Verify existing workspace manager tests**

```bash
cargo test --test cli_smoke workspaces_ -- --nocapture
```

Expected: Pass after expected output adjustments.

- [ ] **Step 5: Commit**

```bash
git add src/cli.rs tests/cli_smoke.rs
git commit -m "feat: group workspace manager rows"
```

## Task 5: Refresh Workspace Manager After Actions

**Files:**

- Modify: `src/cli.rs`
- Test: `tests/cli_smoke.rs`

- [ ] **Step 1: Add tests for refresh after stale cleanup**

Add:

```rust
#[test]
fn workspaces_interactive_cleanup_stale_refreshes_manager() {
    let home = assert_fs::TempDir::new().unwrap();
    let metadata_dir = home.path().join("workspaces");
    std::fs::create_dir_all(&metadata_dir).unwrap();
    write_workspace_metadata(&metadata_dir, "stale-one", "nomux-stale-one", "simple");

    let mut cmd = assert_cmd::Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .write_stdin("C\nq\n")
        .args(["workspaces", "--interactive"])
        .assert()
        .success()
        .stdout(predicates::str::contains("Cleaned up 1 stale workspace"))
        .stdout(predicates::str::contains("No workspaces found."));
}
```

- [ ] **Step 2: Run test**

```bash
cargo test --test cli_smoke workspaces_interactive_cleanup_stale_refreshes_manager -- --nocapture
```

Expected: Fail if the manager does not redraw after cleanup.

- [ ] **Step 3: Update interactive loop**

After `cleanup_stale_workspaces(manager, true)?;`, keep the loop alive and redraw:

```rust
cleanup_stale_workspaces(manager, true)?;
continue;
```

After `kill_other_workspaces(...)`, keep existing refresh behavior:

```rust
kill_other_workspaces(manager, Some(current), true)?;
continue;
```

- [ ] **Step 4: Verify interactive tests**

```bash
cargo test --test cli_smoke workspaces_interactive_ -- --nocapture
```

Expected: Pass.

- [ ] **Step 5: Commit**

```bash
git add src/cli.rs tests/cli_smoke.rs
git commit -m "fix: refresh workspace manager after cleanup"
```

## Task 6: Add In-Manager Kill Selected With Confirmation

**Files:**

- Modify: `src/cli.rs`
- Test: `tests/cli_smoke.rs`

- [ ] **Step 1: Add interactive kill selected test**

Add:

```rust
#[test]
fn workspaces_interactive_k_kills_selected_workspace_after_confirmation() {
    let home = assert_fs::TempDir::new().unwrap();
    let metadata_dir = home.path().join("workspaces");
    std::fs::create_dir_all(&metadata_dir).unwrap();
    write_workspace_metadata(&metadata_dir, "old", "nomux-old", "simple");

    let mut cmd = assert_cmd::Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .write_stdin("1\nk\ny\nq\n")
        .args(["workspaces", "--interactive"])
        .assert()
        .success()
        .stdout(predicates::str::contains("Kill old?"))
        .stdout(predicates::str::contains("Killed workspace old"))
        .stdout(predicates::str::contains("No workspaces found."));
}
```

- [ ] **Step 2: Run test**

```bash
cargo test --test cli_smoke workspaces_interactive_k_kills_selected_workspace_after_confirmation -- --nocapture
```

Expected: Fail until `k` action is wired.

- [ ] **Step 3: Implement `k` action**

In `run_workspaces_interactive`, track a selected row index from numeric input. Add:

```rust
"k" | "K" => {
    let Some(row) = rows.get(selected_index) else {
        println!("No workspace selected.");
        continue;
    };
    println!("Kill {}? This stops its running commands. Type y to confirm.", row.name);
    if read_confirmation()? {
        manager.kill_workspace(&row.name, true)?;
        println!("Killed workspace {}.", row.name);
    }
    continue;
}
```

Use existing manager kill APIs and current confirmation helper style. Do not kill unmanaged backend-only rows unless there is an explicit existing backend deletion path for them.

- [ ] **Step 4: Update manager footer**

Print:

```text
[number] Select   [S] Switch   [K] Kill selected   [A] Kill all except current   [C] Cleanup stale   [R] Refresh   [Q] Close
```

- [ ] **Step 5: Verify workspace manager tests**

```bash
cargo test --test cli_smoke workspaces_ -- --nocapture
```

Expected: Pass.

- [ ] **Step 6: Commit**

```bash
git add src/cli.rs tests/cli_smoke.rs README.md
git commit -m "feat: add selected workspace kill action"
```

---

# Phase 3: Conservative Tabs Polish

## Intent

Tabs should be visible and usable when they exist, but the previous third-row design broke the app several times. This phase keeps the stable two-row shell:

- row 1: menu categories,
- row 2: status/actions/context,
- inline numbered tabs appear on row 2 only when `tabs.len() > 1`.

No separate tab row. No tab rename. No direct "new tab with 2x2 layout" in this phase.

## Task 7: Lock The Two-Row Tab Contract With Tests

**Files:**

- Modify: `plugins/nomux-app-shell/src/main.rs`
- Test: `plugins/nomux-app-shell/src/main.rs`
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Add explicit contract tests**

Add:

```rust
#[test]
fn two_row_contract_single_tab_has_no_tabs_prefix() {
    let plugin = NomuxAppShell {
        tabs: vec![AppTab { position: 0, name: "shell".to_string(), active: true }],
        active_tab_position: Some(0),
        pane_count: Some(1),
        ..Default::default()
    };

    assert_eq!(plugin.show_tab_row(), false);
    assert!(!plugin.detail_status_text(100).contains("Tabs:"));
}

#[test]
fn two_row_contract_multiple_tabs_show_inline_numbered_tabs() {
    let plugin = NomuxAppShell {
        tabs: vec![
            AppTab { position: 0, name: "shell".to_string(), active: true },
            AppTab { position: 1, name: "logs".to_string(), active: false },
        ],
        active_tab_position: Some(0),
        pane_count: Some(1),
        ..Default::default()
    };

    let line = plugin.detail_status_text(120);
    assert!(line.contains("Tabs: [1 shell]  2 logs"));
    assert!(line.contains("Menu Alt+M"));
    assert!(line.contains("Split >"));
    assert!(line.contains("Leave F10"));
}
```

- [ ] **Step 2: Run tests**

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml two_row_contract_ -- --nocapture
```

Expected: Pass or expose any current regression.

- [ ] **Step 3: Update docs to state the contract**

In `plugins/nomux-app-shell/README.md`, add:

```markdown
Tab display contract: the app shell remains two rows. A single-tab workspace does not show a tab strip. When two or more tabs exist, numbered tabs appear inline on the second row with the other common actions.
```

- [ ] **Step 4: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs plugins/nomux-app-shell/README.md docs/validation-log.md
git commit -m "test: lock two row tab contract"
```

## Task 8: Improve Numbered Tab Labels Without Adding Controls

**Files:**

- Modify: `plugins/nomux-app-shell/src/main.rs`
- Test: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Add label truncation test**

Add:

```rust
#[test]
fn tab_strip_keeps_numbers_readable_for_long_names() {
    let plugin = NomuxAppShell {
        tabs: vec![
            AppTab { position: 0, name: "very-long-build-output-pane".to_string(), active: true },
            AppTab { position: 1, name: "server".to_string(), active: false },
            AppTab { position: 2, name: "logs".to_string(), active: false },
        ],
        active_tab_position: Some(0),
        ..Default::default()
    };

    let line = plugin.detail_status_text(80);
    assert!(line.contains("[1 "));
    assert!(line.contains("3 total") || line.contains("2 server"));
    assert!(line.chars().count() <= 80);
}
```

- [ ] **Step 2: Run test**

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_strip_keeps_numbers_readable_for_long_names -- --nocapture
```

Expected: Pass or fail only on truncation.

- [ ] **Step 3: Keep implementation minimal**

When the truncation test fails, update `short_tab_name` only:

```rust
fn short_tab_name(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "tab".to_string();
    }
    let max = 12;
    if trimmed.chars().count() <= max {
        trimmed.to_string()
    } else {
        format!("{}..", trimmed.chars().take(max.saturating_sub(2)).collect::<String>())
    }
}
```

Do not add rename, layout-per-tab, or a tab row.

- [ ] **Step 4: Verify tab-related tests**

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab -- --nocapture
```

Expected: Pass.

- [ ] **Step 5: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs
git commit -m "fix: keep numbered tabs readable"
```

---

# Phase 4: Installation And First-Run Clarity

## Intent

A non-Rust user should understand: run one command, then run `nomux`. They should not need to know what Cargo is. They may need to know that NoMux uses Zellij, but only as a dependency that the installer/doctor checks.

## Task 9: Recheck Install Messaging

**Files:**

- Modify: `README.md`
- Modify: `install.sh`
- Test: `tests/manual_validation_scripts.rs`

- [ ] **Step 1: Add README assertion**

Add or update a test:

```rust
#[test]
fn readme_leads_with_one_command_install_without_cargo_requirement() {
    let readme = std::fs::read_to_string("README.md").unwrap();
    let install_index = readme.find("curl -fsSL").expect("one command install");
    let cargo_index = readme.find("Cargo").unwrap_or(usize::MAX);
    assert!(install_index < cargo_index);
    assert!(readme.contains("You do not need Rust, Cargo, Git, or build tools"));
    assert!(readme.contains("nomux doctor"));
}
```

- [ ] **Step 2: Run test**

```bash
cargo test --test manual_validation_scripts readme_leads_with_one_command_install_without_cargo_requirement -- --nocapture
```

Expected: Pass if README is already clear, otherwise fail until wording is updated.

- [ ] **Step 3: Keep README user-first**

Ensure the top install section says:

```markdown
Install NoMux:

curl -fsSL https://raw.githubusercontent.com/oldrichsmejkal/nomux/main/install.sh | sh

Then:

nomux doctor
nomux
```

Keep source-build instructions below the normal install path.

- [ ] **Step 4: Improve installer completion message**

At the end of `install.sh`, print:

```text
NoMux installed.
Run:
  nomux doctor
  nomux

No Rust/Cargo knowledge is needed for normal use.
```

- [ ] **Step 5: Commit**

```bash
git add README.md install.sh tests/manual_validation_scripts.rs
git commit -m "docs: clarify one command install path"
```

---

# Phase 5: Demo Workspace

## Intent

`nomux demo` should create a safe demonstration workspace that helps users understand NoMux quickly and gives the project a reliable screenshot target.

## Task 10: Add `nomux demo`

**Files:**

- Modify: `src/cli.rs`
- Modify: `src/layouts.rs`
- Test: `tests/cli_smoke.rs`
- Modify: `README.md`

- [ ] **Step 1: Add CLI smoke test**

Add:

```rust
#[test]
fn demo_command_starts_named_demo_workspace_detached() {
    let home = assert_fs::TempDir::new().unwrap();
    let mut cmd = assert_cmd::Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .args(["demo", "--detach"])
        .assert()
        .success()
        .stdout(predicates::str::contains("Started NoMux demo workspace"))
        .stdout(predicates::str::contains("nomux attach demo"));
}
```

- [ ] **Step 2: Run failing test**

```bash
cargo test --test cli_smoke demo_command_starts_named_demo_workspace_detached -- --nocapture
```

Expected: Fail until `demo` command exists.

- [ ] **Step 3: Add CLI command**

In the CLI enum:

```rust
Demo {
    #[arg(long)]
    detach: bool,
}
```

In command dispatch:

```rust
Some(Command::Demo { detach }) => run_demo(
    &paths,
    config
        .as_ref()
        .expect("config is loaded for workspace commands"),
    &manager,
    detach,
),
```

- [ ] **Step 4: Implement demo layout conservatively**

Add a built-in `demo` layout in `src/layouts.rs` with app-shell surface plus panes:

```kdl
layout {
    pane name="nomux-app-shell" size=2 borderless=true { ... }
    pane split_direction="vertical" {
        pane name="shell"
        pane split_direction="horizontal" {
            pane name="demo notes" command="sh" args="-lc" "printf 'NoMux demo\\n\\nTry Split >, + Tab, Session -> Workspaces..., F10 Leave\\n'; sleep 100000"
            pane name="sample log" command="sh" args="-lc" "while true; do date '+demo log %H:%M:%S'; sleep 2; done"
        }
    }
}
```

If generated plugin replacement makes literal KDL awkward, implement `demo` as a normal built-in layout template following existing `BUILTIN_LAYOUTS` patterns.

- [ ] **Step 5: Implement `run_demo` using the same workspace creation path as `nomux new`**

Use workspace name `demo` unless it exists; if duplicate, use the same unique-name logic as unnamed `nomux new`. Add this near `create_default_workspace`:

```rust
fn run_demo(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    detach: bool,
) -> Result<()> {
    let name = manager.available_workspace_name("demo")?;
    let layout = resolve_layout_reference_with_context(
        paths,
        "demo",
        Some(BuiltinLayoutContext {
            workspace_name: name.clone(),
            mouse: config.ui.mouse.clone(),
        }),
        action_surface_for_config(paths, config)?,
    )?;
    if !detach {
        print_first_run_tip();
    }
    let metadata =
        manager.create_workspace_with_action_bar(name, layout, detach, config.ui.show_action_bar)?;
    println!("Started NoMux demo workspace {}", metadata.display_name);
    if detach {
        println!(
            "Attach with: nomux attach {}",
            quote_command_arg(&metadata.display_name)
        );
        print_first_run_tip();
    }
    Ok(())
}
```

This deliberately reuses `create_workspace_with_action_bar`, `resolve_layout_reference_with_context`, and `action_surface_for_config`; do not introduce a second workspace creation path.

- [ ] **Step 6: Update README**

Add:

```markdown
Try the demo:

nomux demo

The demo opens a shell, a notes pane, and a sample log so you can try Split, Tabs, Workspaces, and Leave without setting up a project.
```

- [ ] **Step 7: Verify demo tests**

```bash
cargo test --test cli_smoke demo_ -- --nocapture
```

Expected: Pass.

- [ ] **Step 8: Commit**

```bash
git add src/cli.rs src/layouts.rs tests/cli_smoke.rs README.md
git commit -m "feat: add nomux demo workspace"
```

---

# Phase 6: Balanced E2E Validation

## Intent

Avoid repeating the recent failure where CLI-path validation passed but plugin/mouse-path behavior was broken. Add enough e2e coverage to catch high-risk regressions without building an oversized test harness.

## Task 11: Extend App-Shell E2E Probe To Check Geometry

**Files:**

- Modify: `scripts/manual/app_shell_e2e_probe.py`
- Test: `tests/manual_validation_scripts.rs`
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Add geometry helper**

In `app_shell_e2e_probe.py`:

```python
def list_panes(session):
    result = run([
        "zellij", "--session", session, "action", "list-panes",
        "--json", "--geometry", "--state", "--tab", "--all"
    ])
    return json.loads(result.stdout)

def terminal_panes(panes):
    return [pane for pane in panes if not pane.get("is_plugin") and not pane.get("is_suppressed")]

def assert_side_by_side_below_app_shell(panes):
    terms = terminal_panes(panes)
    if len(terms) < 2:
        raise AssertionError(f"expected at least 2 terminal panes, got {len(terms)}")
    ys = {pane["pane_y"] for pane in terms}
    if min(ys) < 2:
        raise AssertionError(f"terminal pane placed inside app shell area: {terms}")
    widths = sorted(pane["pane_columns"] for pane in terms[:2])
    if widths[0] < 20:
        raise AssertionError(f"split pane width too small: {terms}")
```

- [ ] **Step 2: Add self-test for helper text**

Update self-test output:

```python
print("app_shell_e2e_probe verifies app-shell render, mouse split geometry, tab visibility, workspace manager, and cleanup")
```

Update test assertion to include `workspace manager`.

- [ ] **Step 3: Run self-test**

```bash
cargo test --test manual_validation_scripts app_shell_e2e_probe_self_test_documents_scope -- --nocapture
```

Expected: Pass.

- [ ] **Step 4: Run live e2e probe after implementation**

```bash
scripts/manual/app_shell_e2e_probe.py --session app-shell-e2e-final
```

Expected:

- app shell rows render,
- mouse split does not create top strips,
- tab action can create second tab and inline tab visibility is detected,
- workspace manager can open and close,
- test workspace is killed and backend session deleted.

- [ ] **Step 5: Commit**

```bash
git add scripts/manual/app_shell_e2e_probe.py tests/manual_validation_scripts.rs docs/validation-log.md
git commit -m "test: add app shell e2e geometry checks"
```

## Task 12: Final Install, Test, And Screenshot Preparation

**Files:**

- Modify: `docs/validation-log.md`
- Modify: `README.md`
- Modify: `docs/assets/nomux-screenshot.svg` only after a real screenshot is captured and converted or replaced; otherwise leave the existing screenshot asset untouched.

- [ ] **Step 1: Run full verification**

```bash
cargo fmt --check
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo test
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
cargo install --path . --force
install -m 644 plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm /home/os/.local/share/nomux/plugins/nomux_app_shell.wasm
nomux doctor
```

Expected:

- all tests pass,
- CLI installed,
- plugin installed,
- `nomux doctor` reports app-shell plugin found.

- [ ] **Step 2: Run demo manually for screenshot candidate**

```bash
nomux demo
```

Expected:

- top app shell visible,
- demo notes/log panes visible,
- user can try Split, Tabs, Workspaces, Leave.

- [ ] **Step 3: Capture screenshot**

Use the user's terminal screenshot workflow or a controlled terminal capture. The screenshot should show:

- two-row NoMux app shell,
- at least two panes,
- demo notes/log content,
- not too many debug/test artifacts.

- [ ] **Step 4: Update README screenshot reference if screenshot asset changes**

Keep existing markdown:

```markdown
![NoMux terminal workspace screenshot](docs/assets/nomux-screenshot.svg)
```

If the asset becomes PNG later, update the path once and keep the README user-facing.

- [ ] **Step 5: Commit**

```bash
git add docs/validation-log.md README.md docs/assets/nomux-screenshot.svg
git commit -m "docs: record reliability polish validation"
```

---

# Cross-Phase Validation Checklist

- [ ] App shell remains two rows in normal mode.
- [ ] Single tab does not show `Tabs:`.
- [ ] Multiple tabs show inline numbered tabs on row 2.
- [ ] Menu row remains visible when tabs exist.
- [ ] `Split >` and `Split v` split the remembered terminal pane, not the app-shell row.
- [ ] Split status names the action and target clearly.
- [ ] Workspace manager marks current workspace.
- [ ] Workspace manager groups running/recent/recovery rows.
- [ ] Workspace manager refreshes after kill/cleanup.
- [ ] Bulk kill never kills current workspace.
- [ ] Stale cleanup never touches running workspace.
- [ ] Installer and README keep one-command install first.
- [ ] Source/Cargo path is documented only as an advanced fallback.
- [ ] `nomux demo` works without project setup.
- [ ] Demo is suitable for screenshot after manual visual check.
- [ ] E2E validation covers plugin/mouse path, not only CLI path.
- [ ] Installed plugin matches the tested build hash.

# Self-Review

## Scope Check

This plan is one coherent phase: reliability and discoverability polish for the existing MVP. It intentionally avoids large new surfaces such as dropdown overlays, a bottom plugin, or a third tab row.

## Consistency Check

- The tab plan keeps the proven two-row contract and explicitly forbids the previously fragile third-row behavior.
- The workspace manager improvements build on existing `nomux workspaces` instead of squeezing many workspaces into the top plugin row.
- The demo workspace is a product/demo feature and a screenshot source, not a new workflow engine.
- The install work is wording and verification unless installer behavior is found to contradict the current README.

## Edge Cases Covered

- Mouse first click may not be deliverable to an unfocused plugin pane.
- Split can be requested without a known terminal target.
- Workspace manager can contain many running, stale, exited, and unmanaged rows.
- Bulk actions must not affect the current workspace.
- Single-tab and multi-tab app shell states are tested separately.
- Long tab names must not overflow row 2.
- `/tmp` plugin copies may fail Zellij permissions and must not count as valid live plugin tests.

## Implementation Order Rationale

1. Mouse and pane targeting first, because broken core controls destroy trust.
2. Workspace manager next, because users with many sessions need a safe control center.
3. Conservative tabs after core controls, with tests locking the two-row contract.
4. Install/readme clarity after behavior is stable.
5. Demo workspace after the app is presentable.
6. E2E validation throughout, with final install and screenshot prep last.

## Bounded Implementation Decisions

- Mouse activation: spend one focused spike proving whether Zellij delivers mouse events to an unfocused app-shell plugin. If it does not, implement the visible focus-first guidance and stop trying to force one-click dispatch.
- Demo workspace: use the existing workspace creation path. Add a `demo` built-in layout only if it can follow the same `BUILTIN_LAYOUTS` pattern as `simple`, `dev`, and `grid`; otherwise create the demo from an existing `grid` layout and add demo commands through normal panes.
- Screenshot asset: keep the current SVG until a real terminal screenshot is captured cleanly. Do not replace it with a synthetic mockup.
