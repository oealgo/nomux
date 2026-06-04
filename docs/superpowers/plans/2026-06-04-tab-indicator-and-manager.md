# Tab Indicator And Manager Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Always show the current tab position/name without polluting the action row, and let users click it to open a readable floating tab manager for switching and basic tab actions.

**Architecture:** Keep the app-shell plugin at the proven two-row height. Row 1 remains the menu bar and gains a right-aligned compact tab indicator such as `Tab 1/1 shell`; row 2 remains the status/action row and must not carry full tab lists. Clicking the row-1 tab indicator opens a floating `nomux tabs --interactive` pane, implemented as a CLI manager that uses Zellij `list-tabs`, `go-to-tab`, `new-tab`, and guarded close behavior. Closing a selected non-current tab is only enabled when Zellij exposes a stable tab id; otherwise the manager shows a safe current-tab close fallback and does not guess.

**Tech Stack:** Rust, clap, serde/serde_json, Zellij CLI/action API, zellij-tile plugin APIs, cargo integration tests, existing `plugins/nomux-app-shell` unit tests.

---

## Product Decisions

- Workspace counts are not shown in the two-row app shell. Workspace state stays in `Session -> Workspaces...` and the large workspace manager.
- The app shell stays exactly two rows. Do not add a third tab row.
- Row 1 always tries to show a compact tab indicator when tab data is known:
  - single tab: `Tab 1/1 shell`
  - multiple tabs: `Tab 2/5 server`
  - narrow width fallback: `Tab 2/5`
  - very narrow width fallback: hide the indicator before truncating menu categories.
- Row 2 never starts with `Tabs:`. It remains for workspace/pane context and high-frequency actions such as `+ Tab`, `Split >`, `Split v`, `Layout`, and `Leave F10`.
- If tab data is not known yet, do not render a fake placeholder such as `Tab ?/?` or `[current]`. The plugin already requests a tab refresh; the indicator appears once real tab data arrives.
- Clicking the tab indicator opens a floating manager. It is not a dropdown, because the plugin pane cannot reliably overlay terminal panes like a GUI menu.
- The first implementation should support keyboard-first tab manager actions. Mouse inside the floating manager is explicitly a later enhancement unless it can be done with normal terminal input without increasing risk.
- Tab manager `Switch` validates the requested number against the current tab list before dispatching. It must reject `0`, out-of-range numbers, and stale selections with actionable messages.
- Tab manager `Close` is conservative: `nomux tabs close --yes` closes only the current active tab. `K` in the manager closes the selected tab only if Zellij JSON includes a stable tab id and a `close-tab-by-id` helper is available; otherwise it shows `Close current tab with: nomux tabs close --yes`.

## File Map

- `plugins/nomux-app-shell/src/main.rs`
  - Add tab indicator rendering, right-side placement, row-1 hotspot, and floating tab manager launcher.
  - Keep row 2 and row 3 regression contracts.
- `plugins/nomux-app-shell/README.md`
  - Document the tab indicator, its click behavior, and the two-row contract.
- `src/cli.rs`
  - Add `nomux tabs` command and subcommands or flags.
  - Add help text for `nomux help tabs`.
- `src/backend/zellij.rs`
  - Add narrow public helpers for `list-tabs --json`, `go-to-tab`, `new-tab`, `close-tab`, and `close-tab-by-id` if direct CLI calls in `src/cli.rs` would duplicate process handling.
- `src/control/tabs.rs`
  - New focused module for parsing Zellij tab JSON and formatting/handling CLI tab-manager rows.
- `src/control/mod.rs`
  - Export `tabs`.
- `tests/cli_smoke.rs`
  - Add CLI manager tests using fake Zellij.
- `tests/zellij_tabs.rs`
  - New parser/manager behavior tests if `src/control/tabs.rs` is added.
- `README.md`
  - Update user-facing app-shell description.
- `docs/validation-log.md`
  - Add automated and installed validation evidence after implementation.

---

## Phase 0: Baseline Guardrails

### Task 0A: Verify Zellij Tab JSON Shape

**Files:**
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Capture attached-session tab JSON when possible**

Run in a real attached NoMux/Zellij workspace:

```bash
zellij action list-tabs --json
```

Expected:

- JSON includes `position`, `name`, and `active` fields.
- If JSON also includes a stable id field such as `id` or `tab_id`, record the exact field name for selected-tab close support.
- If no stable id is present, record that selected non-current close is intentionally disabled and only current-tab close is exposed.

- [ ] **Step 2: Record the result**

Append to the validation log:

```markdown
| Zellij tab JSON shape | `zellij action list-tabs --json` in attached workspace | Pass/Blocked; fields observed: position/name/active/<id field or no stable id> |
```

If this cannot be run in the current environment, mark it `Blocked` and continue with parser tests that accept optional ids. Do not block indicator/switch implementation on selected-tab close.

### Task 0B: Record Current Fragile Contracts

**Files:**
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Run existing focused app-shell tab/status tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml two_row_contract_ -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_ -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml menu_items_stay_visible_when_multiple_tabs_exist -- --nocapture
```

Expected:

- `two_row_contract_` passes.
- tab-related tests pass.
- `menu_items_stay_visible_when_multiple_tabs_exist` passes.

- [ ] **Step 2: Run existing full verification before changing behavior**

Run:

```bash
cargo fmt --check
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo test
```

Expected:

- formatter passes,
- plugin tests pass,
- full Rust test suite passes.

- [ ] **Step 3: Add validation-log baseline**

Append a short section under `docs/validation-log.md`:

```markdown
## 2026-06-04 Tab Indicator And Manager

### Baseline

| Check | Command | Result |
| --- | --- | --- |
| App-shell tab/status guardrails | `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml two_row_contract_ -- --nocapture`; `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_ -- --nocapture` | Pass before tab-indicator changes |
| Full baseline | `cargo fmt --check`; `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml`; `cargo test` | Pass before tab-indicator changes |
```

- [ ] **Step 4: Commit baseline log**

Run:

```bash
git add docs/validation-log.md
git commit -m "docs: record tab indicator baseline"
```

Expected:

- commit succeeds,
- no source behavior changed.

---

## Phase 1: Row-1 Tab Indicator

### Task 1: Add A Compact Tab Indicator Helper

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Write failing tests for tab indicator text**

Add tests near the existing tab/status tests:

```rust
#[test]
fn tab_indicator_shows_single_tab_position_and_name() {
    let plugin = NomuxAppShell {
        tabs: vec![AppTab {
            position: 0,
            name: "shell".to_string(),
            active: true,
        }],
        active_tab_position: Some(0),
        ..Default::default()
    };

    assert_eq!(plugin.tab_indicator_text(80).as_deref(), Some("Tab 1/1 shell"));
}

#[test]
fn tab_indicator_shows_active_tab_position_total_and_name() {
    let plugin = NomuxAppShell {
        tabs: vec![
            AppTab {
                position: 0,
                name: "shell".to_string(),
                active: false,
            },
            AppTab {
                position: 1,
                name: "server".to_string(),
                active: true,
            },
            AppTab {
                position: 2,
                name: "logs".to_string(),
                active: false,
            },
        ],
        active_tab_position: Some(1),
        ..Default::default()
    };

    assert_eq!(plugin.tab_indicator_text(80).as_deref(), Some("Tab 2/3 server"));
}

#[test]
fn tab_indicator_uses_position_when_active_flag_is_missing() {
    let plugin = NomuxAppShell {
        tabs: vec![
            AppTab {
                position: 0,
                name: "shell".to_string(),
                active: false,
            },
            AppTab {
                position: 1,
                name: "server".to_string(),
                active: false,
            },
        ],
        active_tab_position: Some(1),
        ..Default::default()
    };

    assert_eq!(plugin.tab_indicator_text(80).as_deref(), Some("Tab 2/2 server"));
}

#[test]
fn tab_indicator_shortens_name_before_it_disappears() {
    let plugin = NomuxAppShell {
        tabs: vec![AppTab {
            position: 0,
            name: "very-long-build-and-test-tab".to_string(),
            active: true,
        }],
        active_tab_position: Some(0),
        ..Default::default()
    };

    assert_eq!(plugin.tab_indicator_text(18).as_deref(), Some("Tab 1/1"));
}
```

- [ ] **Step 2: Run tests and confirm they fail**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_indicator_ -- --nocapture
```

Expected:

- tests fail because `tab_indicator_text` does not exist.

- [ ] **Step 3: Implement `tab_indicator_text`**

Add this helper near `tab_strip_text`:

```rust
fn tab_indicator_text(&self, cols: usize) -> Option<String> {
    if self.tabs.is_empty() {
        return None;
    }

    let active = self
        .tabs
        .iter()
        .find(|tab| tab.active)
        .or_else(|| {
            self.active_tab_position
                .and_then(|position| self.tabs.iter().find(|tab| tab.position == position))
        })
        .unwrap_or(&self.tabs[0]);

    let total = self.tabs.len();
    let prefix = format!("Tab {}/{}", active.position + 1, total);
    let name = short_tab_name(&active.name);
    let full = format!("{prefix} {name}");

    if full.chars().count() <= cols.saturating_sub(2) {
        Some(full)
    } else if prefix.chars().count() <= cols.saturating_sub(2) {
        Some(prefix)
    } else {
        None
    }
}
```

- [ ] **Step 4: Run tab-indicator tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_indicator_ -- --nocapture
```

Expected:

- all `tab_indicator_` tests pass.

### Task 2: Render Indicator Right-Aligned In Row 1

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Write failing render-placement tests**

Add tests near `menu_bar_exposes_core_categories`:

```rust
#[test]
fn menu_bar_renders_right_aligned_tab_indicator_without_hiding_categories() {
    let plugin = NomuxAppShell {
        tabs: vec![AppTab {
            position: 0,
            name: "shell".to_string(),
            active: true,
        }],
        active_tab_position: Some(0),
        ..Default::default()
    };

    let line = segments_to_string(&plugin.styled_menu_bar_segments(100));

    assert!(line.contains("NoMux"));
    assert!(line.contains("Session"));
    assert!(line.contains("Pane"));
    assert!(line.contains("Tabs"));
    assert!(line.contains("Layout"));
    assert!(line.contains("Commands"));
    assert!(line.contains("Help"));
    assert!(line.contains("Tab 1/1 shell"));
}

#[test]
fn menu_bar_hides_tab_indicator_before_truncating_core_menu_on_small_width() {
    let plugin = NomuxAppShell {
        tabs: vec![AppTab {
            position: 0,
            name: "shell".to_string(),
            active: true,
        }],
        active_tab_position: Some(0),
        ..Default::default()
    };

    let line = segments_to_string(&plugin.styled_menu_bar_segments(44));

    assert!(line.contains("NoMux"));
    assert!(line.contains("Session"));
    assert!(line.contains("Pane"));
    assert!(line.contains("Tabs"));
    assert!(!line.contains("Tab 1/1"));
}
```

- [ ] **Step 2: Run render-placement tests and confirm they fail**

Run each filter separately because Cargo accepts one test-name filter per command:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml menu_bar_renders_right_aligned_tab_indicator -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml menu_bar_hides_tab_indicator -- --nocapture
```

Expected:

- tests fail until row-1 indicator rendering is implemented.

- [ ] **Step 3: Add a helper for right-side row-1 placement**

Add this helper near `push_segment`/render helpers if those are local, or near `styled_menu_bar_segments` if simpler:

```rust
fn push_right_segment(
    segments: &mut Vec<StyledSegment>,
    cols: usize,
    row: usize,
    text: &str,
    min_left_gap: usize,
) -> bool {
    let width = text.chars().count();
    if width + min_left_gap >= cols {
        return false;
    }
    let x = cols - width - 1;
    push_segment(segments, x, row, text, |segment| {
        segment.accent = true;
    });
    true
}
```

If `StyledSegment` placement has no collision detection, keep the rule conservative: only render the indicator when `x > current_menu_end + 2`. Do not allow the indicator to overwrite menu labels.

- [ ] **Step 4: Modify `styled_menu_bar_segments`**

Change `styled_menu_bar_segments` so it records the final menu x-position and renders the indicator only when it fits:

```rust
let menu_end = x;
if let Some(indicator) = self.tab_indicator_text(cols) {
    let width = indicator.chars().count();
    if width + 2 < cols {
        let indicator_x = cols.saturating_sub(width + 1);
        if indicator_x > menu_end + 1 {
            push_segment(&mut segments, indicator_x, 0, &indicator, |segment| {
                segment.accent = true;
            });
        }
    }
}
```

Keep the existing category rendering unchanged before this block.

- [ ] **Step 5: Run placement and existing click tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml menu_bar_renders_right_aligned_tab_indicator -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml menu_bar_hides_tab_indicator -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml rendered_top_bar_labels_are_clickable -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml top_bar_click_opens_matching_category -- --nocapture
```

Expected:

- new row-1 indicator tests pass,
- existing category click tests still pass.

### Task 3: Remove Full Tab Lists From Idle Row 2

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Update failing row-2 contract tests**

Replace the old assertion style in existing tests:

```rust
assert!(line.contains("Tabs: [1 shell]  2 logs"));
```

with:

```rust
assert!(!line.contains("Tabs:"));
assert!(line.contains("+ Tab"));
assert!(line.contains("Split >"));
assert!(line.contains("Leave F10"));
```

Add this explicit regression test:

```rust
#[test]
fn multi_tab_workspace_keeps_tab_identity_on_menu_row_not_status_row() {
    let plugin = NomuxAppShell {
        mode: Mode::Idle,
        workspace_name: Some("client-api".to_string()),
        tabs: vec![
            AppTab {
                position: 0,
                name: "shell".to_string(),
                active: false,
            },
            AppTab {
                position: 1,
                name: "server".to_string(),
                active: true,
            },
        ],
        active_tab_position: Some(1),
        pane_count: Some(2),
        active_pane_title: Some("server".to_string()),
        ..Default::default()
    };

    let first = segments_to_string(&plugin.styled_menu_bar_segments(120));
    let second = segments_to_string(&plugin.styled_second_row_segments(120));
    let third = segments_to_string(&plugin.styled_third_row_segments(120));

    assert!(first.contains("Tab 2/2 server"));
    assert!(!second.contains("Tabs:"));
    assert!(second.contains("client-api"));
    assert!(second.contains("2 panes: server"));
    assert!(second.contains("+ Tab"));
    assert!(second.contains("Split >"));
    assert!(third.trim().is_empty());
}
```

- [ ] **Step 2: Run row-2 contract tests and confirm failures**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml two_row_contract_ -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml multi_tab_workspace_keeps_tab_identity -- --nocapture
```

Expected:

- tests fail until `detail_status_text` no longer prepends `Tabs:`.

- [ ] **Step 3: Simplify `detail_status_text`**

Change it to never push the full tab strip in idle mode:

```rust
fn detail_status_text(&self, cols: usize) -> String {
    let actions = "Menu Alt+M Leave F10 + Tab Split > Split v Layout";
    let context = self.status_context_text();
    let mut parts = vec![actions.to_string()];
    if !context.trim().is_empty() {
        parts.push(context);
    }
    fit_line(&parts.join(" | "), cols)
}
```

Keep `tabs_items_line` for the `Tabs` menu. Do not delete it.

- [ ] **Step 4: Run row-count and row-2 tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml two_row_contract_ -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml multi_tab_workspace_keeps_tab_identity -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml menu_items_stay_visible_when_multiple_tabs_exist -- --nocapture
```

Expected:

- all pass,
- row 3 remains empty,
- row 2 has actions and context, not tab lists.

- [ ] **Step 5: Commit Phase 1**

Run:

```bash
git add plugins/nomux-app-shell/src/main.rs
git commit -m "feat: show compact tab indicator in app shell"
```

Expected:

- commit succeeds.

---

## Phase 2: Clickable Indicator Opens Floating Tab Manager

### Task 4: Add Row-1 Indicator Hotspot

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Write failing hotspot tests**

Add tests near `rendered_top_bar_labels_are_clickable`:

```rust
#[test]
fn tab_indicator_click_opens_tab_manager_without_opening_tabs_menu_category() {
    let mut plugin = NomuxAppShell {
        tabs: vec![AppTab {
            position: 0,
            name: "shell".to_string(),
            active: true,
        }],
        active_tab_position: Some(0),
        ..Default::default()
    };
    let segment = plugin
        .styled_menu_bar_segments(100)
        .into_iter()
        .find(|segment| segment.text.contains("Tab 1/1 shell"))
        .expect("tab indicator segment");
    let column = segment.x + segment.text.find("Tab 1/1").unwrap();

    assert!(plugin.handle_mouse(&Mouse::LeftClick(0, column)));

    assert_eq!(plugin.mode, Mode::HintOpen);
    assert!(plugin.status.contains("Opening tab manager"));
}
```

- [ ] **Step 2: Run test and confirm failure**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_indicator_click_opens_tab_manager -- --nocapture
```

Expected:

- fails because the indicator has no hotspot behavior yet.

- [ ] **Step 3: Add `HotspotAction::OpenTabManager`**

Extend the enum:

```rust
enum HotspotAction {
    GoToTab(usize),
    NewTab,
    SplitRight,
    SplitDown,
    PrevTab,
    NextTab,
    LeaveRunning,
    Help,
    OpenMenu,
    OpenTabManager,
    SessionActivate,
    SessionPrev,
    SessionNext,
    SessionNew,
    SessionRefresh,
    CloseTab,
}
```

- [ ] **Step 4: Add tab-manager command builder**

Add a method near `workspace_manager_command`:

```rust
fn tab_manager_command(&self) -> Vec<String> {
    vec![
        "zellij".to_string(),
        "action".to_string(),
        "new-pane".to_string(),
        "--floating".to_string(),
        "--close-on-exit".to_string(),
        "--width".to_string(),
        "64%".to_string(),
        "--height".to_string(),
        "45%".to_string(),
        "--name".to_string(),
        "NoMux Tabs".to_string(),
        "--".to_string(),
        "nomux".to_string(),
        "tabs".to_string(),
        "--interactive".to_string(),
    ]
}
```

Add a test:

```rust
#[test]
fn tab_manager_command_opens_floating_pane_that_closes_on_exit() {
    let plugin = NomuxAppShell::default();
    let command = plugin.tab_manager_command();

    assert!(command.contains(&"--floating".to_string()));
    assert!(command.contains(&"--close-on-exit".to_string()));
    assert!(command.contains(&"NoMux Tabs".to_string()));
    assert!(command
        .windows(2)
        .any(|window| window[0] == "nomux" && window[1] == "tabs"));
    assert!(command.contains(&"--interactive".to_string()));
}
```

- [ ] **Step 5: Add `open_tab_manager` and dispatch**

Add:

```rust
fn open_tab_manager(&mut self) {
    let command = self.tab_manager_command();
    let mut context = BTreeMap::new();
    context.insert("nomux".to_string(), "tab-manager".to_string());
    dispatch_run_command_owned(&command, context);
    self.hint("Opening tab manager.");
}
```

Update `execute_hotspot`:

```rust
HotspotAction::OpenTabManager => self.open_tab_manager(),
```

Update `handle_run_command_result`:

```rust
Some("tab-manager") => {
    if exit_code == Some(0) {
        self.hint("Tab manager closed.");
    } else {
        let message = String::from_utf8_lossy(&stderr);
        self.hint(&format!("Could not open tab manager: {}", message.trim()));
    }
    return true;
}
```

- [ ] **Step 6: Add row-1 hotspot detection**

Add a helper:

```rust
fn tab_indicator_hotspot(&self, cols: usize) -> Option<Hotspot> {
    let indicator = self.tab_indicator_text(cols)?;
    let segments = self.styled_menu_bar_segments(cols);
    let segment = segments
        .into_iter()
        .find(|segment| segment.text.contains(&indicator))?;
    Some(Hotspot {
        start: segment.x,
        end: segment.x + indicator.chars().count(),
        action: HotspotAction::OpenTabManager,
    })
}
```

Before `category_at_column` in `handle_mouse`, add:

```rust
if line == 0 {
    let cols = if self.last_cols == 0 { 80 } else { self.last_cols };
    if let Some(hotspot) = self.tab_indicator_hotspot(cols) {
        if (hotspot.start..hotspot.end).contains(column) {
            self.execute_hotspot(hotspot.action);
            return true;
        }
    }
}
```

Keep category clicks after this block.

- [ ] **Step 7: Run hotspot and category click tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_indicator_click_opens_tab_manager -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_manager_command_opens_floating_pane -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml rendered_top_bar_labels_are_clickable -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml top_bar_click_opens_matching_category -- --nocapture
```

Expected:

- all pass,
- clicking `Tab N/M` opens tab manager,
- clicking `Tabs` menu label still opens the Tabs menu.

- [ ] **Step 8: Commit Phase 2**

Run:

```bash
git add plugins/nomux-app-shell/src/main.rs
git commit -m "feat: open tab manager from app shell indicator"
```

Expected:

- commit succeeds.

---

## Phase 3: CLI Tab Manager

### Task 5: Add Tab Parsing And Row Formatting Module

**Files:**
- Create: `src/control/tabs.rs`
- Modify: `src/control/mod.rs`
- Create: `tests/zellij_tabs.rs`

- [ ] **Step 1: Write parser tests**

Create `tests/zellij_tabs.rs`:

```rust
use nomux::control::tabs::{parse_zellij_tabs, TabRow};

#[test]
fn parses_zellij_tab_json_rows() {
    let rows = parse_zellij_tabs(
        r#"[
            {"position":0,"name":"shell","active":false,"id":10},
            {"position":1,"name":"server","active":true,"id":11}
        ]"#,
    )
    .unwrap();

    assert_eq!(
        rows,
        vec![
            TabRow {
                position: 0,
                name: "shell".to_string(),
                active: false,
                id: Some(10),
            },
            TabRow {
                position: 1,
                name: "server".to_string(),
                active: true,
                id: Some(11),
            },
        ]
    );
}

#[test]
fn tab_manager_lines_mark_current_tab() {
    let rows = vec![
        TabRow {
            position: 0,
            name: "shell".to_string(),
            active: false,
            id: Some(10),
        },
        TabRow {
            position: 1,
            name: "server".to_string(),
            active: true,
            id: Some(11),
        },
    ];

    let output = nomux::control::tabs::render_tab_manager(&rows, Some(1));

    assert!(output.contains("NoMux Tabs"));
    assert!(output.contains("> [2] server        current"));
    assert!(output.contains("[number] Select"));
    assert!(output.contains("[Enter/S] Switch"));
    assert!(output.contains("[N] New tab"));
    assert!(output.contains("[K] Close selected"));
    assert!(output.contains("[Q] Close"));
}

#[test]
fn tab_manager_footer_does_not_advertise_selected_close_without_ids() {
    let rows = vec![TabRow {
        position: 0,
        name: "shell".to_string(),
        active: true,
        id: None,
    }];

    let output = nomux::control::tabs::render_tab_manager(&rows, Some(0));

    assert!(output.contains("[K] Close current help"));
    assert!(!output.contains("[K] Close selected"));
}
```

- [ ] **Step 2: Run parser tests and confirm failure**

Run:

```bash
cargo test --test zellij_tabs -- --nocapture
```

Expected:

- fails because `control::tabs` does not exist.

- [ ] **Step 3: Implement `src/control/tabs.rs`**

Create:

```rust
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabRow {
    pub position: usize,
    pub name: String,
    pub active: bool,
    pub id: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct ZellijTabJsonRow {
    position: usize,
    name: Option<String>,
    active: Option<bool>,
    #[serde(alias = "tab_id")]
    id: Option<usize>,
}

pub fn parse_zellij_tabs(json: &str) -> Result<Vec<TabRow>, String> {
    let rows: Vec<ZellijTabJsonRow> =
        serde_json::from_str(json).map_err(|err| format!("invalid zellij tabs JSON: {err}"))?;
    Ok(rows
        .into_iter()
        .map(|row| TabRow {
            position: row.position,
            name: row
                .name
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| format!("Tab {}", row.position + 1)),
            active: row.active.unwrap_or(false),
            id: row.id,
        })
        .collect())
}

pub fn render_tab_manager(rows: &[TabRow], selected: Option<usize>) -> String {
    let mut output = String::new();
    output.push_str("NoMux Tabs                                      [Q] Close\n");
    if rows.is_empty() {
        output.push_str("No tabs reported by Zellij.\n");
    } else {
        for (index, row) in rows.iter().enumerate() {
            let marker = if selected == Some(index) { ">" } else { " " };
            let current = if row.active { "        current" } else { "" };
            output.push_str(&format!(
                "{marker} [{}] {}{}\n",
                row.position + 1,
                sanitize_tab_name(&row.name),
                current
            ));
        }
    }
    let close_hint = if rows.iter().any(|row| row.id.is_some()) {
        "[K] Close selected..."
    } else {
        "[K] Close current help"
    };
    output.push_str(&format!(
        "\n[number] Select   [Enter/S] Switch   [N] New tab   {close_hint}   [R] Refresh   [Q] Close\n"
    ));
    output
}

fn sanitize_tab_name(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}
```

Add an extra parser test for the no-id case:

```rust
#[test]
fn parses_tabs_without_stable_ids() {
    let rows = parse_zellij_tabs(
        r#"[{"position":0,"name":"shell","active":true}]"#,
    )
    .unwrap();

    assert_eq!(rows[0].id, None);
    assert_eq!(rows[0].position, 0);
    assert!(rows[0].active);
}

#[test]
fn invalid_tab_json_returns_actionable_error() {
    let error = parse_zellij_tabs("not json").unwrap_err();
    assert!(error.contains("invalid zellij tabs JSON"));
}
```

- [ ] **Step 4: Export the module**

Modify `src/control/mod.rs`:

```rust
pub mod tabs;
```

- [ ] **Step 5: Run parser tests**

Run:

```bash
cargo test --test zellij_tabs -- --nocapture
```

Expected:

- parser and render tests pass.

### Task 6: Add `nomux tabs` CLI Surface

**Files:**
- Modify: `src/cli.rs`
- Modify: `src/backend/zellij.rs`
- Modify: `tests/cli_smoke.rs`

- [ ] **Step 1: Write failing CLI smoke tests**

Add tests to `tests/cli_smoke.rs`:

```rust
#[test]
fn tabs_command_lists_current_tabs_with_actions() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":false},{"position":1,"name":"server","active":true}]"#,
    );

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("tabs")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("NoMux Tabs"))
        .stdout(contains("> [2] server"))
        .stdout(contains("[N] New tab"))
        .stdout(contains("[K] Close current help"));
}

#[test]
fn tabs_switch_dispatches_go_to_tab() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":true},{"position":1,"name":"server","active":false}]"#,
    );
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["tabs", "switch", "2"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Switched to tab 2"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action go-to-tab 2"));
}

#[test]
fn tabs_switch_rejects_unknown_tab_number_before_dispatch() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":true},{"position":1,"name":"server","active":false}]"#,
    );
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["tabs", "switch", "9"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .failure()
        .stderr(contains("No tab 9"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(!log.contains("go-to-tab 9"));
}

#[test]
fn tabs_interactive_number_then_enter_switches_and_exits() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":true},{"position":1,"name":"server","active":false}]"#,
    );
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["tabs", "--interactive"])
        .write_stdin("2\n\n")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Selected tab 2."))
        .stdout(contains("Switched to tab 2"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action go-to-tab 2"));
}

#[test]
fn tabs_interactive_k_closes_selected_tab_by_id_after_confirmation() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":true,"id":10},{"position":1,"name":"server","active":false,"id":11}]"#,
    );
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["tabs", "--interactive"])
        .write_stdin("2\nk\nyes\n")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Selected tab 2."))
        .stdout(contains("Closed tab 2"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action close-tab-by-id 11"));
}

#[test]
fn tabs_interactive_k_without_stable_id_refuses_to_guess() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_json(
        r#"[{"position":0,"name":"shell","active":true},{"position":1,"name":"server","active":false}]"#,
    );
    let log_path = fake_zellij.path().join("zellij.log");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["tabs", "--interactive"])
        .write_stdin("2\nk\nq\n")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Selected tab 2."))
        .stderr(contains("Cannot close selected tab safely"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(!log.contains("close-tab-by-id"));
    assert!(!log.contains("close-tab"));
}

#[test]
fn tabs_command_reports_list_tabs_failure() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_tabs_error("not inside a zellij session");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.arg("tabs")
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .failure()
        .stderr(contains("zellij action list-tabs --json exited"));
}
```

Add helper:

```rust
fn fake_zellij_dir_with_tabs_json(tabs_json: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    let log = dir.path().join("zellij.log");
    let tabs = dir.path().join("tabs.json");
    std::fs::write(&tabs, tabs_json).unwrap();
    std::fs::write(
        &binary,
        format!(
            r#"#!/bin/sh
if [ -n "$NOMUX_FAKE_ZELLIJ_LOG" ]; then
  printf '%s\n' "$*" >> "$NOMUX_FAKE_ZELLIJ_LOG"
fi
if [ "$1" = "--config" ]; then
  shift 2
fi
if [ "$1" = "action" ] && [ "$2" = "list-tabs" ]; then
  /bin/cat '{tabs_path}'
  exit 0
fi
if [ "$1" = "action" ] && [ "$2" = "go-to-tab" ]; then
  exit 0
fi
if [ "$1" = "action" ] && [ "$2" = "new-tab" ]; then
  exit 0
fi
if [ "$1" = "action" ] && [ "$2" = "close-tab" ]; then
  exit 0
fi
if [ "$1" = "action" ] && [ "$2" = "close-tab-by-id" ]; then
  exit 0
fi
exit 0
"#,
            tabs_path = tabs.display()
        ),
    )
    .unwrap();
    std::fs::write(&log, "").unwrap();
    make_executable(&binary);
    dir
}

fn fake_zellij_dir_with_tabs_error(message: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("zellij");
    std::fs::write(
        &binary,
        format!(
            r#"#!/bin/sh
if [ "$1" = "--config" ]; then
  shift 2
fi
if [ "$1" = "action" ] && [ "$2" = "list-tabs" ]; then
  echo "{message}" >&2
  exit 1
fi
exit 0
"#
        ),
    )
    .unwrap();
    make_executable(&binary);
    dir
}
```

- [ ] **Step 2: Run new CLI tests and confirm failure**

Run each filter separately:

```bash
cargo test --test cli_smoke tabs_command_lists_current_tabs_with_actions -- --nocapture
cargo test --test cli_smoke tabs_switch_dispatches_go_to_tab -- --nocapture
cargo test --test cli_smoke tabs_switch_rejects_unknown_tab_number_before_dispatch -- --nocapture
cargo test --test cli_smoke tabs_interactive_number_then_enter_switches_and_exits -- --nocapture
cargo test --test cli_smoke tabs_interactive_k_closes_selected_tab_by_id_after_confirmation -- --nocapture
cargo test --test cli_smoke tabs_interactive_k_without_stable_id_refuses_to_guess -- --nocapture
cargo test --test cli_smoke tabs_command_reports_list_tabs_failure -- --nocapture
```

Expected:

- fail because `nomux tabs` does not exist.

- [ ] **Step 3: Add clap commands**

Add to `Command`:

```rust
Tabs {
    #[arg(long)]
    interactive: bool,
    #[command(subcommand)]
    command: Option<TabCommand>,
},
```

Add:

```rust
#[derive(Debug, Subcommand)]
pub enum TabCommand {
    Switch { tab: usize },
    New,
    Close {
        #[arg(long)]
        yes: bool,
    },
    Refresh,
}
```

- [ ] **Step 4: Add Zellij tab helpers**

In `src/backend/zellij.rs`, add public methods on `ZellijBackend`:

```rust
pub fn list_tabs_json(&self) -> anyhow::Result<String> {
    let output = self.command().args(["action", "list-tabs", "--json"]).output()?;
    if !output.status.success() {
        anyhow::bail!("zellij action list-tabs --json exited with {}", output.status);
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn go_to_tab(&self, one_based_tab: usize) -> anyhow::Result<()> {
    let status = self
        .command()
        .args(["action", "go-to-tab", &one_based_tab.to_string()])
        .status()?;
    if !status.success() {
        anyhow::bail!("zellij action go-to-tab exited with {status}");
    }
    Ok(())
}

pub fn close_tab_by_id(&self, tab_id: usize) -> anyhow::Result<()> {
    let status = self
        .command()
        .args(["action", "close-tab-by-id", &tab_id.to_string()])
        .status()?;
    if !status.success() {
        anyhow::bail!("zellij action close-tab-by-id exited with {status}");
    }
    Ok(())
}
```

Existing `new_active_tab` and `close_active_tab` can be reused for new/close behavior.

- [ ] **Step 5: Implement `run_tabs`**

In `src/cli.rs`, add:

```rust
fn run_tabs(
    backend: &ZellijBackend,
    interactive: bool,
    command: Option<TabCommand>,
) -> Result<()> {
    match command {
        Some(TabCommand::Switch { tab }) => {
            if tab == 0 {
                bail!("tab numbers start at 1");
            }
            let rows = current_tab_rows(backend)?;
            if !rows.iter().any(|row| row.position + 1 == tab) {
                bail!("No tab {tab}");
            }
            backend.go_to_tab(tab)?;
            println!("Switched to tab {tab}");
            Ok(())
        }
        Some(TabCommand::New) => {
            backend.new_active_tab("")?;
            println!("Opened a new tab");
            Ok(())
        }
        Some(TabCommand::Close { yes }) => {
            if !yes {
                bail!("refusing to close current tab\nConfirm with: nomux tabs close --yes");
            }
            backend.close_active_tab("")?;
            println!("Closed current tab");
            Ok(())
        }
        Some(TabCommand::Refresh) | None => {
            if interactive {
                run_tabs_interactive(backend)
            } else {
                let rows = current_tab_rows(backend)?;
                let selected = selected_tab_index(&rows);
                print!("{}", nomux::control::tabs::render_tab_manager(&rows, selected));
                Ok(())
            }
        }
    }
}
```

Add helpers:

```rust
fn current_tab_rows(backend: &ZellijBackend) -> Result<Vec<nomux::control::tabs::TabRow>> {
    let json = backend.list_tabs_json()?;
    nomux::control::tabs::parse_zellij_tabs(&json).map_err(|err| anyhow::anyhow!(err))
}

fn selected_tab_index(rows: &[nomux::control::tabs::TabRow]) -> Option<usize> {
    rows.iter().position(|row| row.active).or_else(|| (!rows.is_empty()).then_some(0))
}
```

Wire in `run()`:

```rust
Some(Command::Tabs { interactive, command }) => run_tabs(&backend, interactive, command),
```

- [ ] **Step 6: Implement simple interactive loop**

Add:

```rust
fn run_tabs_interactive(backend: &ZellijBackend) -> Result<()> {
    let mut selected = 0usize;
    loop {
        let rows = current_tab_rows(backend)?;
        if rows.is_empty() {
            print!("{}", nomux::control::tabs::render_tab_manager(&rows, None));
        } else if selected >= rows.len() {
            selected = 0;
            print!("{}", nomux::control::tabs::render_tab_manager(&rows, Some(selected)));
        } else {
            print!("{}", nomux::control::tabs::render_tab_manager(&rows, Some(selected)));
        }
        std::io::stdout().flush()?;

        let mut input = String::new();
        if std::io::stdin().read_line(&mut input)? == 0 {
            return Ok(());
        }
        let input = input.trim();
        match input {
            "" | "s" | "S" => {
                let Some(row) = rows.get(selected) else {
                    eprintln!("No tab selected.");
                    continue;
                };
                backend.go_to_tab(row.position + 1)?;
                println!("Switched to tab {}", row.position + 1);
                return Ok(());
            }
            "q" | "Q" => return Ok(()),
            "n" | "N" => {
                backend.new_active_tab("")?;
                println!("Opened a new tab");
                return Ok(());
            }
            "r" | "R" => continue,
            "k" | "K" => {
                let Some(row) = rows.get(selected) else {
                    eprintln!("No tab selected.");
                    continue;
                };
                if let Some(tab_id) = row.id {
                    eprintln!(
                        "Close tab {} ({})? Type `yes` to confirm.",
                        row.position + 1,
                        row.name
                    );
                    let mut confirmation = String::new();
                    if std::io::stdin().read_line(&mut confirmation)? == 0 {
                        return Ok(());
                    }
                    if confirmation.trim() == "yes" {
                        backend.close_tab_by_id(tab_id)?;
                        println!("Closed tab {}", row.position + 1);
                        return Ok(());
                    }
                    println!("Close cancelled.");
                } else {
                    eprintln!("Cannot close selected tab safely because Zellij did not report a stable tab id. Close the current tab with: nomux tabs close --yes");
                }
            }
            value => {
                if let Ok(number) = value.parse::<usize>() {
                    if number == 0 {
                        eprintln!("Tab numbers start at 1.");
                    } else if let Some(index) = rows.iter().position(|row| row.position + 1 == number) {
                        selected = index;
                        println!("Selected tab {number}.");
                    } else {
                        eprintln!("No tab {number}.");
                    }
                } else {
                    eprintln!("Unknown command: {value}");
                }
            }
        }
    }
}
```

This loop intentionally exits after switch, new tab, or confirmed selected-tab close so the floating pane closes and returns focus to the workspace. It does not keep a manager open after switching.

- [ ] **Step 7: Run CLI tests**

Run:

```bash
cargo test --test zellij_tabs -- --nocapture
cargo test --test cli_smoke tabs_command_lists_current_tabs_with_actions -- --nocapture
cargo test --test cli_smoke tabs_switch_dispatches_go_to_tab -- --nocapture
cargo test --test cli_smoke tabs_switch_rejects_unknown_tab_number_before_dispatch -- --nocapture
cargo test --test cli_smoke tabs_interactive_number_then_enter_switches_and_exits -- --nocapture
cargo test --test cli_smoke tabs_interactive_k_closes_selected_tab_by_id_after_confirmation -- --nocapture
cargo test --test cli_smoke tabs_interactive_k_without_stable_id_refuses_to_guess -- --nocapture
```

Expected:

- all pass.

- [ ] **Step 8: Add help topic and help tests**

Add to `print_help_topic("topics")`:

```rust
println!("  tabs      Current tab list and tab-manager actions");
```

Add branch:

```rust
"tabs" => {
    println!("Tabs");
    println!("  nomux tabs");
    println!("  nomux tabs --interactive");
    println!("  nomux tabs switch 2");
    println!("  nomux tabs new");
    println!("  nomux tabs close --yes");
    println!("Inside the app shell, click the top-right Tab N/M label to open the tab manager.");
    Ok(())
}
```

Add test:

```rust
#[test]
fn contextual_help_exposes_tabs_manager() {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["help", "tabs"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("nomux tabs --interactive"))
        .stdout(contains("Tab N/M"));
}
```

Run:

```bash
cargo test --test cli_smoke contextual_help_exposes_tabs_manager -- --nocapture
cargo test --test cli_smoke contextual_help_lists_topics -- --nocapture
```

Expected:

- both pass.

- [ ] **Step 9: Commit Phase 3**

Run:

```bash
git add src/control/mod.rs src/control/tabs.rs src/backend/zellij.rs src/cli.rs tests/zellij_tabs.rs tests/cli_smoke.rs
git commit -m "feat: add tab manager cli"
```

Expected:

- commit succeeds.

---

## Phase 4: Documentation And Validation

### Task 7: Update User-Facing Docs

**Files:**
- Modify: `README.md`
- Modify: `plugins/nomux-app-shell/README.md`
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Update README app-shell section**

Add text under the app-shell controls section:

```markdown
The top row also shows the current tab, for example `Tab 1/1 shell` or
`Tab 2/5 server`. Click that label to open the tab manager. The tab manager is
a floating pane with one row per tab, so tab switching stays readable without
crowding the normal action row.
```

Do not claim workspace count is always visible. Keep workspace count/state under the `nomux workspaces` section.

- [ ] **Step 2: Update plugin README contract**

Replace the old tab display contract with:

```markdown
Tab display contract: the app shell remains two rows. Row 1 is the menu bar and
may include a right-aligned compact tab indicator (`Tab 2/5 server`) when tab
data is known. Row 2 is the status/action row and must not render full tab
lists in idle mode. Clicking the tab indicator opens `nomux tabs --interactive`
in a floating pane.
```

- [ ] **Step 3: Add validation-log implementation rows**

Append:

```markdown
### Tab Indicator And Manager Implementation

| Check | Command | Result |
| --- | --- | --- |
| Row-1 indicator tests | `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_indicator_ -- --nocapture` | Pass |
| Row-count contract | `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml two_row_contract_ -- --nocapture` | Pass: row 3 remains empty; row 2 does not render full tab lists |
| CLI tab manager | `cargo test --test zellij_tabs -- --nocapture`; `cargo test --test cli_smoke tabs_ -- --nocapture` | Pass |
```

- [ ] **Step 4: Run documentation-related tests**

Run:

```bash
cargo test --test cli_smoke screenshot_asset_uses_current_visible_control_labels -- --nocapture
cargo test --test manual_validation_scripts readme_ -- --nocapture
```

Expected:

- pass, or update assertions if they intentionally describe old tab placement.

- [ ] **Step 5: Commit docs**

Run:

```bash
git add README.md plugins/nomux-app-shell/README.md docs/validation-log.md
git commit -m "docs: document tab indicator and manager"
```

Expected:

- commit succeeds.

---

## Phase 5: Full Verification, Install, And Push

### Task 8: Full Automated Verification

**Files:**
- No planned source edits unless tests reveal a real defect.

- [ ] **Step 1: Run focused regression suite**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_indicator_ -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml two_row_contract_ -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_manager -- --nocapture
cargo test --test zellij_tabs -- --nocapture
cargo test --test cli_smoke tabs_ -- --nocapture
```

Expected:

- all pass.

- [ ] **Step 2: Run full suite**

Run:

```bash
cargo fmt --check
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo test
```

Expected:

- formatter passes,
- all plugin tests pass,
- all Rust tests pass.

- [ ] **Step 3: Build and install locally**

Run:

```bash
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
cargo install --path . --force
install -m 644 plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm /home/os/.local/share/nomux/plugins/nomux_app_shell.wasm
nomux --version
nomux help tabs
nomux doctor
sha256sum /home/os/.cargo/bin/nomux /home/os/.local/share/nomux/plugins/nomux_app_shell.wasm
```

Expected:

- CLI installs,
- plugin artifact installs,
- `nomux help tabs` includes `nomux tabs --interactive`,
- `nomux doctor` finds the app-shell plugin,
- hashes are recorded for the validation log.

### Task 9: Bounded Live Validation

**Files:**
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Run a bounded render probe**

Run:

```bash
session="nomux-tab-manager-probe-$(date +%s)"
nomux new --detach "$session"
nomux attach "$session"
```

Inside the attached workspace:

1. Confirm row 1 shows a tab indicator such as `Tab 1/1 shell`.
2. Confirm row 2 has no `Tabs:` prefix.
3. Open a new tab using the visible `+ Tab` action or `nomux action --workspace "$session" new-tab`.
4. Confirm row 1 changes to `Tab 2/2 ...` or equivalent.
5. Click the row-1 tab indicator.
6. Confirm a floating `NoMux Tabs` manager opens.
7. Press `1` then `Enter`.
8. Confirm it switches to tab 1 and the floating pane closes.
9. Press `F10` to leave running.

Cleanup:

```bash
nomux kill "$session" --yes
nomux sessions | rg "$session" || true
```

Expected:

- manager opens and closes,
- switching works,
- no stale test workspace remains.

- [ ] **Step 2: Record live validation**

Append a row:

```markdown
| Live tab manager smoke | `nomux new --detach <session>`; attached; opened tab; clicked `Tab N/M`; selected tab row | Pass/Fail with observed row text and cleanup result |
```

If live validation cannot be completed in the current environment, record it as `Blocked` with the exact missing condition. Do not silently mark it pass.

### Task 10: Final Commit And Push

**Files:**
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Commit validation evidence**

Run:

```bash
git add docs/validation-log.md
git commit -m "docs: record tab manager validation"
```

Expected:

- commit succeeds.

- [ ] **Step 2: Verify clean worktree**

Run:

```bash
git status --short
```

Expected:

- no output.

- [ ] **Step 3: Push**

Run:

```bash
git push
```

Expected:

- branch pushes to `origin/implement/discoverable-controls-ready`.

---

## Self-Review

- **Spec coverage:** Covers always-visible tab position/name, avoids workspace counts in the app shell, uses a floating tab manager instead of a dropdown, keeps two rows, supports keyboard-first switch/new/close paths, updates docs, installs locally, and validates with automated and live checks.
- **Known risk:** `nomux tabs --interactive` runs inside a floating pane. Switching tabs should close the pane because the command exits, but live validation must prove this in an attached client.
- **Regression focus:** The plan explicitly protects category clicks, row-2 readability, empty row 3, no `Tabs:` prefix in idle row 2, and existing app-shell menu behavior.
- **Scope control:** Mouse inside the floating tab manager is not required in the first implementation. The clickable part is the app-shell `Tab N/M` indicator. The manager itself is keyboard-first and readable.
- **No placeholders:** Every task has concrete files, commands, expected results, and code/test shapes. 
