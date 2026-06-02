# App Shell UX Improvements Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the NoMux app shell feel like a discoverable terminal app by showing live tabs/status, making common tab/layout/session operations direct, and reducing mux jargon.

**Architecture:** Keep the reliable two-row Zellij plugin pane. Subscribe to Zellij live state events (`TabUpdate`, `PaneUpdate`, `ModeUpdate`) and render row 2 as adaptive state plus direct actions instead of a static shortcut hint. Use direct Zellij plugin APIs where reliable, and use narrow `nomux` command bridges for NoMux-specific operations such as quick layouts and workspace creation.

**Tech Stack:** Rust, `zellij-tile` 0.44.3 plugin API, existing NoMux CLI/action model, existing plugin unit tests, fake-Zellij CLI tests.

---

## Product Direction

The current styled two-row menu is visually better, but the UX still hides important state and makes common operations indirect. The next version should treat the plugin as a compact app shell:

- Row 1: persistent app menu categories.
- Row 2: adaptive live state and quickest actions.
- Row 2 should show a real workspace label when generated layout configuration
  can pass one to the plugin; otherwise it should omit the label rather than
  guessing.
- If one tab exists, row 2 should show workspace, pane count, menu/help/leave.
- If multiple tabs exist, row 2 should always show a tab strip.
- Layout actions should be direct buttons, not hints.
- Session actions should use user language: "Leave running" and "Switch workspace", not primarily "Detach".
- Tabs should be visible, clickable, and easy to switch.
- Help and confirmations should be contextual and mouse-friendly.

Do not add real dropdown overlays in this plan. The two-row shell is the product surface.

## Files And Responsibilities

- `plugins/nomux-app-shell/src/main.rs`
  - Read plugin configuration such as `workspace_name`.
  - Store live tab, pane, and mode state.
  - Render adaptive row 2.
  - Handle tab/status/menu hotspots.
  - Dispatch tab, layout, session, and confirmation actions.
  - Keep plugin unit tests close to the code.

- `src/cli.rs`
  - Add `nomux action layout reset` or `nomux action layout simple` support if absent.
  - Keep direct CLI fallback consistent with plugin labels.

- `src/control/menu.rs`
  - Keep exported menu model aligned with plugin labels and layout reset action.

- `src/layouts.rs`
  - Pass workspace context into the app-shell plugin KDL configuration.

- `tests/layout_resolution.rs`
  - Verify generated plugin layouts include the workspace name.

- `tests/cli_smoke.rs`
  - Test layout reset/simple CLI fallback and label/help parity.

- `plugins/nomux-app-shell/README.md`
  - Document validated app-shell behavior, live tab/status row, layout bridge, and limitations.

- `docs/validation-log.md`
  - Record automated verification and remaining live attached-terminal validation.

## Task 0: Pass Workspace Context To The Plugin

**Files:**
- Modify: `src/layouts.rs`
- Modify: `tests/layout_resolution.rs`
- Modify: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Write the failing layout test**

Add to `tests/layout_resolution.rs`:

```rust
#[test]
fn builtin_layout_plugin_configuration_includes_workspace_name() {
    let temp = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp.path().to_path_buf());
    let plugin_path = layouts::app_shell_plugin_path(&paths);
    std::fs::create_dir_all(plugin_path.parent().unwrap()).unwrap();
    std::fs::write(&plugin_path, b"plugin").unwrap();

    let layout = layouts::resolve_layout_reference_with_context(
        &paths,
        "simple",
        Some(layouts::BuiltinLayoutContext {
            workspace_name: "client-api".to_string(),
            mouse: MouseMode::Auto,
        }),
        ActionSurface::from_mode(&paths, true, AppShellMode::Plugin).unwrap(),
    )
    .unwrap();

    let contents = std::fs::read_to_string(layout).unwrap();

    assert!(contents.contains("workspace_name \"client-api\""));
}
```

- [ ] **Step 2: Write the failing plugin config test**

Add inside the plugin tests:

```rust
#[test]
fn plugin_load_reads_workspace_name_from_configuration() {
    let mut plugin = NomuxAppShell::default();
    let mut config = BTreeMap::new();
    config.insert("workspace_name".to_string(), "client-api".to_string());

    plugin.load(config);

    assert_eq!(plugin.workspace_name.as_deref(), Some("client-api"));
}
```

- [ ] **Step 3: Run tests to verify they fail**

Run:

```bash
cargo test --test layout_resolution builtin_layout_plugin_configuration_includes_workspace_name
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml plugin_load_reads_workspace_name
```

Expected: both tests fail because generated plugin KDL does not include `workspace_name`, and plugin state does not store it.

- [ ] **Step 4: Pass workspace name through generated plugin KDL**

In `src/layouts.rs`, update `builtin_layout_contents` so the plugin replacement receives `context`:

```rust
ActionSurface::Plugin { wasm_path } => {
    replace_action_bar_pane_with_top_plugin(layout.contents, wasm_path, 3, context)
}
```

Update helper signatures:

```rust
fn replace_action_bar_pane_with_top_plugin(
    contents: &str,
    wasm_path: &PathBuf,
    size: u16,
    context: Option<&BuiltinLayoutContext>,
) -> String
```

```rust
fn plugin_app_shell_pane(
    wasm_path: &PathBuf,
    size: u16,
    context: Option<&BuiltinLayoutContext>,
) -> String
```

Build the KDL line:

```rust
let workspace_line = context
    .map(|context| {
        format!(
            "            workspace_name \"{}\"\n",
            kdl_string_escape(&context.workspace_name)
        )
    })
    .unwrap_or_default();
```

Include `{workspace_line}` inside the plugin block after `menu_command`.

For quick layouts where no `BuiltinLayoutContext` exists, pass `None` and omit the line. Update every call site of `replace_action_bar_pane_with_top_plugin` and `plugin_app_shell_pane` so built-in layouts pass `context`, while quick layouts pass `None`.

- [ ] **Step 5: Store workspace name in plugin state**

Extend `NomuxAppShell`:

```rust
workspace_name: Option<String>,
```

In `load`:

```rust
self.workspace_name = configuration
    .get("workspace_name")
    .map(|value| value.trim().to_string())
    .filter(|value| !value.is_empty());
```

- [ ] **Step 6: Run focused tests**

Run:

```bash
cargo test --test layout_resolution builtin_layout_plugin_configuration_includes_workspace_name
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml plugin_load_reads_workspace_name
```

Expected: pass.

- [ ] **Step 7: Commit**

```bash
git add src/layouts.rs tests/layout_resolution.rs plugins/nomux-app-shell/src/main.rs
git commit -m "feat: pass workspace context to app shell"
```

## Task 1: Subscribe To Live Zellij State

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Write failing tests for live tab and pane state**

Add these tests inside `mod tests` in `plugins/nomux-app-shell/src/main.rs`:

```rust
#[test]
fn tab_update_tracks_visible_tabs_and_active_tab() {
    let mut plugin = NomuxAppShell::default();

    assert!(plugin.update(Event::TabUpdate(vec![
        TabInfo {
            position: 0,
            name: "shell".to_string(),
            active: false,
            ..Default::default()
        },
        TabInfo {
            position: 1,
            name: "server".to_string(),
            active: true,
            selectable_tiled_panes_count: 3,
            ..Default::default()
        },
    ])));

    assert_eq!(
        plugin.tabs,
        vec![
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
        ]
    );
    assert_eq!(plugin.active_tab_position, Some(1));
}

#[test]
fn pane_update_tracks_active_tab_pane_count_and_title() {
    let mut plugin = NomuxAppShell {
        active_tab_position: Some(1),
        ..Default::default()
    };
    let mut panes = std::collections::HashMap::new();
    panes.insert(
        1,
        vec![
            PaneInfo {
                id: 1,
                title: "shell".to_string(),
                is_plugin: false,
                is_focused: false,
                ..Default::default()
            },
            PaneInfo {
                id: 2,
                title: "server".to_string(),
                is_plugin: false,
                is_focused: true,
                ..Default::default()
            },
            PaneInfo {
                id: 3,
                title: "nomux-app-shell".to_string(),
                is_plugin: true,
                is_focused: false,
                ..Default::default()
            },
        ],
    );

    assert!(plugin.update(Event::PaneUpdate(PaneManifest { panes })));

    assert_eq!(plugin.pane_count, Some(2));
    assert_eq!(plugin.active_pane_title.as_deref(), Some("server"));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_update_tracks_visible_tabs_and_active_tab
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml pane_update_tracks_active_tab_pane_count_and_title
```

Expected: fail because `AppTab`, `tabs`, `active_tab_position`, `pane_count`, and `active_pane_title` do not exist and `update` does not handle these events.

- [ ] **Step 3: Add plugin state structs and subscriptions**

In `plugins/nomux-app-shell/src/main.rs`, add the `HashMap` import and state:

```rust
use std::collections::{BTreeMap, HashMap};
```

Add near the existing row structs:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
struct AppTab {
    position: usize,
    name: String,
    active: bool,
}
```

Extend `NomuxAppShell`:

```rust
workspace_name: Option<String>,
tabs: Vec<AppTab>,
active_tab_position: Option<usize>,
pane_count: Option<usize>,
active_pane_title: Option<String>,
zellij_mode: Option<String>,
last_cols: usize,
```

If `workspace_name` already exists from Task 0, keep one field only. `last_cols`
will be used by mouse hit-testing; initialize it to `80` in a manual
`Default` implementation, or keep it `0` and use `80` as the click fallback.

Update `load` subscription:

```rust
subscribe(&[
    EventType::Key,
    EventType::Mouse,
    EventType::RunCommandResult,
    EventType::TabUpdate,
    EventType::PaneUpdate,
    EventType::ModeUpdate,
]);
```

Add `update` branches:

```rust
Event::TabUpdate(tabs) => {
    self.tabs = tabs
        .into_iter()
        .map(|tab| AppTab {
            position: tab.position,
            name: if tab.name.trim().is_empty() {
                format!("Tab {}", tab.position + 1)
            } else {
                tab.name
            },
            active: tab.active,
        })
        .collect();
    self.active_tab_position = self.tabs.iter().find(|tab| tab.active).map(|tab| tab.position);
    true
}
Event::PaneUpdate(manifest) => {
    self.update_pane_state(manifest);
    true
}
Event::ModeUpdate(mode) => {
    self.zellij_mode = Some(format!("{:?}", mode.mode));
    true
}
```

Add helper:

```rust
fn update_pane_state(&mut self, manifest: PaneManifest) {
    let tab_position = self.active_tab_position.unwrap_or(0);
    let panes = manifest.panes.get(&tab_position).cloned().unwrap_or_default();
    let terminal_panes: Vec<_> = panes.iter().filter(|pane| !pane.is_plugin && !pane.is_suppressed).collect();
    self.pane_count = Some(terminal_panes.len());
    self.active_pane_title = terminal_panes
        .iter()
        .find(|pane| pane.is_focused)
        .map(|pane| pane.title.clone())
        .filter(|title| !title.trim().is_empty());
}
```

- [ ] **Step 4: Run focused tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_update_tracks_visible_tabs_and_active_tab
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml pane_update_tracks_active_tab_pane_count_and_title
```

Expected: both tests pass.

- [ ] **Step 5: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs
git commit -m "feat: track app shell zellij state"
```

## Task 2: Render Adaptive Row 2 With Persistent Tabs

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Write failing tests for one-tab and multi-tab status rows**

Add tests:

```rust
#[test]
fn idle_status_shows_workspace_pane_count_and_leave_when_single_tab() {
    let plugin = NomuxAppShell {
        workspace_name: Some("client-api".to_string()),
        tabs: vec![AppTab {
            position: 0,
            name: "shell".to_string(),
            active: true,
        }],
        active_tab_position: Some(0),
        pane_count: Some(2),
        active_pane_title: Some("server".to_string()),
        ..Default::default()
    };

    let line = plugin.idle_status_text(100);

    assert!(line.contains("client-api"));
    assert!(line.contains("2 panes"));
    assert!(line.contains("server"));
    assert!(line.contains("Menu Alt+M"));
    assert!(line.contains("Help F1"));
    assert!(line.contains("Leave F10"));
    assert!(!line.contains("Tabs:"));
}

#[test]
fn idle_status_shows_persistent_tab_strip_when_multiple_tabs_exist() {
    let plugin = NomuxAppShell {
        tabs: vec![
            AppTab {
                position: 0,
                name: "shell".to_string(),
                active: true,
            },
            AppTab {
                position: 1,
                name: "server".to_string(),
                active: false,
            },
            AppTab {
                position: 2,
                name: "logs".to_string(),
                active: false,
            },
        ],
        active_tab_position: Some(0),
        pane_count: Some(3),
        ..Default::default()
    };

    let line = plugin.idle_status_text(120);

    assert!(line.contains("Tabs: [1 shell]  2 server  3 logs"));
    assert!(line.contains("+ Tab"));
    assert!(line.contains("Prev"));
    assert!(line.contains("Next"));
    assert!(line.contains("Leave F10"));
}

#[test]
fn idle_status_shows_non_normal_zellij_mode_when_known() {
    let plugin = NomuxAppShell {
        pane_count: Some(2),
        zellij_mode: Some("Resize".to_string()),
        ..Default::default()
    };

    let line = plugin.idle_status_text(100);

    assert!(line.contains("mode: Resize"));
}

#[test]
fn tab_strip_collapses_cleanly_when_tabs_do_not_fit() {
    let plugin = NomuxAppShell {
        tabs: (0..9)
            .map(|index| AppTab {
                position: index,
                name: format!("long-tab-name-{index}"),
                active: index == 4,
            })
            .collect(),
        pane_count: Some(2),
        ..Default::default()
    };

    let line = plugin.idle_status_text(50);

    assert!(line.contains("[5 long-tab-nam]"));
    assert!(line.contains("9 total"));
    assert!(line.chars().count() <= 50);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml idle_status_shows
```

Expected: fail because `idle_status_text` does not exist.

- [ ] **Step 3: Implement adaptive status text**

Add methods:

```rust
fn idle_status_text(&self, cols: usize) -> String {
    let pane_summary = match (self.pane_count, self.active_pane_title.as_deref()) {
        (Some(count), Some(title)) => format!("{count} panes  focus: {title}"),
        (Some(1), None) => "1 pane".to_string(),
        (Some(count), None) => format!("{count} panes"),
        (None, _) => "panes unknown".to_string(),
    };
    let workspace = self
        .workspace_name
        .as_deref()
        .map(|name| format!("{name}  |  "))
        .unwrap_or_default();
    let mode = self
        .zellij_mode
        .as_deref()
        .filter(|mode| *mode != "Normal" && *mode != "Locked")
        .map(|mode| format!("  |  mode: {mode}"))
        .unwrap_or_default();

    if self.tabs.len() > 1 {
        fit_line(
            &format!(
                "{workspace}Tabs: {}  |  + Tab  Prev  Next  |  {}{mode}  |  Leave F10",
                self.tab_strip_text(cols),
                pane_summary
            ),
            cols,
        )
    } else {
        fit_line(
            &format!("{workspace}{pane_summary}{mode}  |  Menu Alt+M  Help F1  Leave F10"),
            cols,
        )
    }
}

fn tab_strip_text(&self, cols: usize) -> String {
    let mut pieces = Vec::new();
    for tab in &self.tabs {
        let label = short_tab_name(&tab.name);
        if tab.active {
            pieces.push(format!("[{} {}]", tab.position + 1, label));
        } else {
            pieces.push(format!("{} {}", tab.position + 1, label));
        }
    }
    let full = pieces.join("  ");
    if full.chars().count() <= cols.saturating_sub(35) {
        full
    } else {
        let active = self.tabs.iter().find(|tab| tab.active);
        match active {
            Some(tab) => format!("[{} {}]  ... {} total", tab.position + 1, short_tab_name(&tab.name), self.tabs.len()),
            None => format!("{} tabs", self.tabs.len()),
        }
    }
}

fn short_tab_name(name: &str) -> String {
    let clean = name.trim();
    let clean = if clean.is_empty() { "tab" } else { clean };
    clean.chars().take(12).collect()
}
```

Change `styled_second_row_segments` for `Mode::Idle | Mode::HintOpen`:

```rust
let text = if matches!(self.mode, Mode::Idle) {
    self.idle_status_text(cols)
} else {
    self.status.clone()
};
push_segment(&mut segments, 1, 1, &text, |segment| {
    segment.accent = matches!(self.mode, Mode::HintOpen);
});
```

- [ ] **Step 4: Run tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml idle_status_shows
```

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs
git commit -m "feat: render app shell live status row"
```

## Task 3: Make Persistent Tabs Clickable

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Write failing tests for status-row tab clicks**

Add tests:

```rust
#[test]
fn status_hotspots_include_visible_tabs_and_new_tab_action() {
    let plugin = NomuxAppShell {
        tabs: vec![
            AppTab { position: 0, name: "shell".into(), active: true },
            AppTab { position: 1, name: "server".into(), active: false },
        ],
        ..Default::default()
    };

    let hotspots = plugin.status_hotspots(100);

    assert!(hotspots.iter().any(|hotspot| matches!(hotspot.action, HotspotAction::GoToTab(1))));
    assert!(hotspots.iter().any(|hotspot| matches!(hotspot.action, HotspotAction::NewTab)));
    assert!(hotspots.iter().any(|hotspot| matches!(hotspot.action, HotspotAction::LeaveRunning)));
    assert!(hotspots.iter().all(|hotspot| hotspot.start >= STATUS_ROW_X));
}

#[test]
fn clicking_status_tab_switches_to_that_tab() {
    let mut plugin = NomuxAppShell {
        tabs: vec![
            AppTab { position: 0, name: "shell".into(), active: true },
            AppTab { position: 1, name: "server".into(), active: false },
        ],
        ..Default::default()
    };
    let hotspot = plugin
        .status_hotspots(100)
        .into_iter()
        .find(|hotspot| matches!(hotspot.action, HotspotAction::GoToTab(1)))
        .expect("tab hotspot");

    assert!(plugin.handle_mouse(&Mouse::LeftClick(1, hotspot.start)));
    assert_eq!(plugin.mode, Mode::HintOpen);
    assert!(plugin.status.contains("Switching to tab 2"));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml status_hotspots_include_visible_tabs_and_new_tab_action
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml clicking_status_tab_switches_to_that_tab
```

Expected: fail because `HotspotAction`, `status_hotspots`, and status click handling do not exist.

- [ ] **Step 3: Implement hotspots and tab dispatch**

Add:

```rust
const STATUS_ROW_X: usize = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
enum HotspotAction {
    GoToTab(usize),
    NewTab,
    PrevTab,
    NextTab,
    LeaveRunning,
    Help,
    OpenMenu,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Hotspot {
    start: usize,
    end: usize,
    action: HotspotAction,
}
```

Add method:

```rust
fn status_hotspots(&self, cols: usize) -> Vec<Hotspot> {
    let line = self.idle_status_text(cols);
    let mut hotspots = Vec::new();
    for tab in &self.tabs {
        let label = if tab.active {
            format!("[{} {}]", tab.position + 1, short_tab_name(&tab.name))
        } else {
            format!("{} {}", tab.position + 1, short_tab_name(&tab.name))
        };
        if let Some(start) = line.find(&label) {
            let start = STATUS_ROW_X + start;
            hotspots.push(Hotspot {
                start,
                end: start + label.chars().count(),
                action: HotspotAction::GoToTab(tab.position),
            });
        }
    }
    for (label, action) in [
        ("+ Tab", HotspotAction::NewTab),
        ("Prev", HotspotAction::PrevTab),
        ("Next", HotspotAction::NextTab),
        ("Leave F10", HotspotAction::LeaveRunning),
        ("Help F1", HotspotAction::Help),
        ("Menu Alt+M", HotspotAction::OpenMenu),
    ] {
        if let Some(start) = line.find(label) {
            let start = STATUS_ROW_X + start;
            hotspots.push(Hotspot {
                start,
                end: start + label.chars().count(),
                action,
            });
        }
    }
    hotspots
}
```

In `handle_mouse`, before existing line-1 menu-specific branches:

```rust
if *line == 1 && matches!(self.mode, Mode::Idle | Mode::HintOpen) {
    let cols = if self.last_cols == 0 { 80 } else { self.last_cols };
    if let Some(hotspot) = self
        .status_hotspots(cols)
        .into_iter()
        .find(|hotspot| (hotspot.start..hotspot.end).contains(column))
    {
        self.execute_hotspot(hotspot.action);
        return true;
    }
}
```

In `render`, remember the last rendered width before drawing:

```rust
self.last_cols = cols;
```

Add:

```rust
fn execute_hotspot(&mut self, action: HotspotAction) {
    match action {
        HotspotAction::GoToTab(position) => {
            dispatch_go_to_tab(position);
            self.hint(&format!("Switching to tab {}.", position + 1));
        }
        HotspotAction::NewTab => self.execute(MenuAction::NewTab),
        HotspotAction::PrevTab => self.execute(MenuAction::PrevTab),
        HotspotAction::NextTab => self.execute(MenuAction::NextTab),
        HotspotAction::LeaveRunning => self.execute(MenuAction::Detach),
        HotspotAction::Help => self.execute(MenuAction::Help),
        HotspotAction::OpenMenu => {
            self.mode = Mode::MenuOpen;
            self.category = 0;
            self.item = 0;
            self.status = "Menu open. Arrows move, Enter selects, Esc closes.".to_string();
        }
    }
}
```

Add dispatch:

```rust
#[cfg(not(test))]
fn dispatch_go_to_tab(position: usize) {
    // zellij-tile's plugin helper accepts the zero-based TabInfo.position.
    // The server converts it to the internal one-based GoToTab action.
    go_to_tab(position as u32);
}

#[cfg(test)]
fn dispatch_go_to_tab(_position: usize) {}
```

If `go_to_tab` is unavailable in `zellij-tile` 0.44.3, replace it with:

```rust
// The CLI action expects the user-visible one-based tab number.
run_command(&["zellij", "action", "go-to-tab", &(position + 1).to_string()], BTreeMap::new());
```

- [ ] **Step 4: Run tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml status_hotspots_include_visible_tabs_and_new_tab_action
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml clicking_status_tab_switches_to_that_tab
```

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs
git commit -m "feat: make app shell tabs clickable"
```

## Task 4: Replace Layout Hint With Direct Layout Actions And Reset

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`
- Modify: `src/cli.rs`
- Modify: `src/control/menu.rs`
- Modify: `tests/cli_smoke.rs`

- [ ] **Step 1: Write failing CLI test for layout reset**

Add to `tests/cli_smoke.rs`:

```rust
#[test]
fn layout_action_applies_reset_simple_layout_to_active_tab() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "1")
        .env("ZELLIJ_SESSION_NAME", "nomux-dev")
        .args(["action", "layout", "reset"])
        .assert()
        .success()
        .stdout(contains("Applied layout reset"));
}
```

- [ ] **Step 2: Write failing plugin test for direct layout items**

Add:

```rust
#[test]
fn layout_menu_exposes_direct_common_layouts_and_reset() {
    let plugin = NomuxAppShell {
        mode: Mode::MenuOpen,
        category: 3,
        ..Default::default()
    };

    let line = plugin.items_line();

    assert!(line.contains("2 columns"));
    assert!(line.contains("2 rows"));
    assert!(line.contains("2x2 grid"));
    assert!(line.contains("Reset"));
    assert!(!line.contains("Choose layout"));
}
```

- [ ] **Step 3: Run tests to verify they fail**

Run:

```bash
cargo test --test cli_smoke layout_action_applies_reset_simple_layout_to_active_tab
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml layout_menu_exposes_direct
```

Expected: fail because reset/simple is not accepted and plugin still has a layout hint.

- [ ] **Step 4: Add reset/simple CLI support**

In `src/cli.rs`, update layout shape parsing so `"reset"` and `"simple"` resolve to the same built-in simple layout used at startup. The expected action path is:

```rust
let shape = match shape.as_str() {
    "reset" | "simple" => "simple",
    "2x1" | "1x2" | "2x2" => shape.as_str(),
    other => bail!("unknown layout '{other}'; expected 2x1, 1x2, 2x2, or reset"),
};
```

Make the success message:

```rust
println!("Applied layout {shape_label}.");
```

where reset prints `Applied layout reset.`

- [ ] **Step 5: Add direct layout menu actions**

In plugin `MenuAction`, replace `LayoutsHint` with:

```rust
Layout2Columns,
Layout2Rows,
Layout2x2,
LayoutReset,
```

Change `Category::Layout` items to:

```rust
Self::Layout => &[
    MenuItem { label: "2 columns", key: "", action: MenuAction::Layout2Columns },
    MenuItem { label: "2 rows", key: "", action: MenuAction::Layout2Rows },
    MenuItem { label: "2x2 grid", key: "", action: MenuAction::Layout2x2 },
    MenuItem { label: "Reset", key: "", action: MenuAction::LayoutReset },
],
```

Add dispatch:

```rust
MenuAction::Layout2Columns => self.apply_layout("2x1", "2 columns"),
MenuAction::Layout2Rows => self.apply_layout("1x2", "2 rows"),
MenuAction::Layout2x2 => self.apply_layout("2x2", "2x2 grid"),
MenuAction::LayoutReset => self.apply_layout("reset", "reset"),
```

Add helper:

```rust
fn apply_layout(&mut self, shape: &str, label: &str) {
    let mut context = BTreeMap::new();
    context.insert("nomux".to_string(), format!("layout:{shape}"));
    dispatch_run_command(&["nomux", "action", "layout", shape], context);
    self.hint(&format!("Applying layout {label}."));
}
```

In `handle_run_command_result`, handle layout bridge results before the default branch:

```rust
Some(value) if value.starts_with("layout:") => {
    let shape = value.trim_start_matches("layout:");
    if exit_code == Some(0) {
        self.hint(&format!("Layout changed to {shape}."));
    } else {
        let message = String::from_utf8_lossy(&stderr);
        self.hint(&format!("Layout change failed: {}", message.trim()));
    }
    return true;
}
```

Update `src/control/menu.rs` layout menu labels to match:

```rust
"2 Columns"
"2 Rows"
"2x2 Grid"
"Reset Layout"
```

- [ ] **Step 6: Run focused tests**

Run:

```bash
cargo test --test cli_smoke layout_action_applies_reset_simple_layout_to_active_tab
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml layout_menu_exposes_direct
```

Expected: pass.

- [ ] **Step 7: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs src/cli.rs src/control/menu.rs tests/cli_smoke.rs
git commit -m "feat: expose direct app shell layouts"
```

## Task 5: Improve Session Language And Direct Workspace Actions

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`
- Modify: `src/control/menu.rs`
- Modify: `plugins/nomux-app-shell/README.md`

- [ ] **Step 1: Write failing plugin tests for user-language session labels**

Add:

```rust
#[test]
fn session_menu_uses_user_language_for_leave_and_switch() {
    let plugin = NomuxAppShell {
        mode: Mode::MenuOpen,
        category: 0,
        ..Default::default()
    };

    let line = plugin.items_line();

    assert!(line.contains("Switch workspace"));
    assert!(line.contains("New workspace"));
    assert!(line.contains("Leave running F10"));
    assert!(!line.contains("Detach current session"));
}

#[test]
fn new_workspace_action_creates_detached_workspace_without_nested_attach() {
    let mut plugin = NomuxAppShell::default();

    plugin.execute(MenuAction::NewWorkspace);

    assert_eq!(plugin.mode, Mode::HintOpen);
    assert!(plugin.status.contains("Starting a new workspace"));
    assert!(plugin.status.contains("Switch workspace"));
}

#[test]
fn workspace_picker_shows_state_and_direct_actions() {
    let plugin = NomuxAppShell {
        mode: Mode::SessionPicker,
        session_rows: vec![
            SessionRow {
                name: "client-api".to_string(),
                backend_session: "client-api".to_string(),
                state: "running".to_string(),
                layout: "dev".to_string(),
                pane_summary: Some("3 panes".to_string()),
                last_used: Some("2026-06-03T10:15:00Z".to_string()),
                command: vec!["nomux".to_string(), "attach".to_string(), "client-api".to_string()],
            },
            SessionRow {
                name: "old-probe".to_string(),
                backend_session: "old-probe".to_string(),
                state: "stale".to_string(),
                layout: "grid".to_string(),
                pane_summary: None,
                last_used: None,
                command: vec!["nomux".to_string(), "cleanup".to_string(), "old-probe".to_string(), "--yes".to_string()],
            },
        ],
        selected_session: 0,
        ..Default::default()
    };

    let line = plugin.session_picker_line();

    assert!(line.contains("Workspaces 1/2"));
    assert!(line.contains("client-api"));
    assert!(line.contains("running"));
    assert!(line.contains("3 panes"));
    assert!(line.contains("[Switch]"));
    assert!(line.contains("[Prev]"));
    assert!(line.contains("[Next]"));
    assert!(line.contains("[New]"));
    assert!(line.contains("[Refresh]"));
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml session_menu_uses_user_language
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml new_workspace_action_creates_detached_workspace_without_nested_attach
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml workspace_picker_shows_state_and_direct_actions
```

Expected: fail because current labels still say attach/switch and detach, the new workspace action is absent, and the picker does not yet expose direct controls.

- [ ] **Step 3: Update session menu labels and actions**

Change session items:

```rust
Self::Session => &[
    MenuItem {
        label: "Switch workspace",
        key: "",
        action: MenuAction::AttachSwitchHint,
    },
    MenuItem {
        label: "New workspace",
        key: "",
        action: MenuAction::NewWorkspace,
    },
    MenuItem {
        label: "Leave running",
        key: "F10",
        action: MenuAction::Detach,
    },
],
```

Add `MenuAction::NewWorkspace` and dispatch:

```rust
MenuAction::NewWorkspace => {
    let mut context = BTreeMap::new();
    context.insert("nomux".to_string(), "new-workspace".to_string());
    dispatch_run_command(&["nomux", "new", "--detach"], context);
    self.hint("Starting a new workspace. Use Switch workspace when it appears.");
}
```

Do not run plain `nomux new` from the plugin while already inside Zellij; that can create confusing nested attach behavior. The plugin should create the workspace detached, then the user can switch via the Session picker.

Handle the command result:

```rust
Some("new-workspace") => {
    if exit_code == Some(0) {
        self.status = "Workspace created. Loading workspaces...".to_string();
        self.load_sessions();
    } else {
        let message = String::from_utf8_lossy(&stderr);
        self.hint(&format!("Could not create workspace: {}", message.trim()));
    }
    return true;
}
```

Change detach hint:

```rust
self.hint("Left workspace running. Reopen with `nomux`.");
```

Update `src/control/menu.rs` labels:

```rust
"Switch Workspace..."
"New Workspace..."
"Leave Running"
```

- [ ] **Step 4: Make the workspace picker a usable reconnect surface**

Keep the picker in row 2, but make the row read like a small app control instead of a raw status message.

Change `session_picker_line` to use user language and direct actions:

```rust
fn session_picker_line(&self) -> String {
    if self.session_rows.is_empty() {
        return "Workspaces: none found  [New]  [Refresh]  Esc close".to_string();
    }
    let row = &self.session_rows[self.selected_session];
    let detail = row
        .pane_summary
        .as_deref()
        .or(row.last_used.as_deref())
        .unwrap_or("no details");
    let primary = if matches!(row.state.as_str(), "running" | "exited" | "unmanaged") {
        "Switch"
    } else {
        "Clean up"
    };
    fit_line(
        &format!(
            "Workspaces {}/{}: {}  {}  {}  {}  [{}]  [Prev] [Next] [New] [Refresh]  Esc close",
            self.selected_session + 1,
            self.session_rows.len(),
            row.name,
            row.state,
            row.layout,
            detail,
            primary
        ),
        self.last_cols.max(80),
    )
}
```

Add picker hotspots for `[Switch]`, `[Clean up]`, `[Prev]`, `[Next]`, `[New]`, and `[Refresh]`. Reuse the existing `move_session_selection`, `activate_selected_session`, `load_sessions`, and `NewWorkspace` action rather than creating a separate modal.

Extend `HotspotAction`:

```rust
SessionActivate,
SessionPrev,
SessionNext,
SessionNew,
SessionRefresh,
```

Add:

```rust
fn session_picker_hotspots(&self) -> Vec<Hotspot> {
    let line = self.session_picker_line();
    let mut hotspots = Vec::new();
    for (label, action) in [
        ("[Switch]", HotspotAction::SessionActivate),
        ("[Clean up]", HotspotAction::SessionActivate),
        ("[Prev]", HotspotAction::SessionPrev),
        ("[Next]", HotspotAction::SessionNext),
        ("[New]", HotspotAction::SessionNew),
        ("[Refresh]", HotspotAction::SessionRefresh),
    ] {
        if let Some(start) = line.find(label) {
            hotspots.push(Hotspot {
                start: STATUS_ROW_X + start,
                end: STATUS_ROW_X + start + label.chars().count(),
                action,
            });
        }
    }
    hotspots
}
```

In `handle_mouse`, replace the old "click anywhere activates selected session" behavior with hotspot lookup:

```rust
if *line == 1 && self.mode == Mode::SessionPicker {
    if let Some(hotspot) = self
        .session_picker_hotspots()
        .into_iter()
        .find(|hotspot| (hotspot.start..hotspot.end).contains(column))
    {
        self.execute_hotspot(hotspot.action);
        return true;
    }
}
```

Add these `execute_hotspot` branches:

```rust
HotspotAction::SessionActivate => self.activate_selected_session(),
HotspotAction::SessionPrev => self.move_session_selection(-1),
HotspotAction::SessionNext => self.move_session_selection(1),
HotspotAction::SessionNew => self.execute(MenuAction::NewWorkspace),
HotspotAction::SessionRefresh => self.load_sessions(),
```

Behavior rules:

- `running`, `exited`, and `unmanaged` rows use `[Switch]` and call the existing switch/attach dispatch.
- `stale` rows use `[Clean up]` and show the cleanup command as an actionable hint; do not silently delete metadata from the plugin.
- `[New]` creates a detached workspace through `nomux new --detach`, then reloads the picker.
- `[Refresh]` reruns `nomux sessions --json`.
- If there are many rows, the picker remains one selected row with Prev/Next rather than trying to draw a list in a two-row plugin.

- [ ] **Step 5: Run tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml session_menu_uses_user_language
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml new_workspace_action_creates_detached_workspace_without_nested_attach
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml workspace_picker_shows_state_and_direct_actions
cargo test --test control_menu session_menu_exposes_attach_switch_entry_for_reconnect
```

Expected: pass after updating old control-menu test names/expectations.

- [ ] **Step 6: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs src/control/menu.rs plugins/nomux-app-shell/README.md
git commit -m "feat: clarify app shell session actions"
```

## Task 6: Improve Tabs Menu With Actual Tabs

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Write failing test for tab menu rendering actual tabs**

Add:

```rust
#[test]
fn tabs_menu_lists_actual_tabs_before_tab_actions() {
    let plugin = NomuxAppShell {
        mode: Mode::MenuOpen,
        category: 2,
        tabs: vec![
            AppTab { position: 0, name: "shell".into(), active: true },
            AppTab { position: 1, name: "server".into(), active: false },
        ],
        ..Default::default()
    };

    let line = plugin.items_line();

    assert!(line.contains("[1 shell]"));
    assert!(line.contains("2 server"));
    assert!(line.contains("+ New"));
    assert!(line.contains("Rename"));
    assert!(line.contains("Close"));
}

#[test]
fn clicking_tabs_menu_tab_switches_to_that_tab() {
    let mut plugin = NomuxAppShell {
        mode: Mode::MenuOpen,
        category: 2,
        tabs: vec![
            AppTab { position: 0, name: "shell".into(), active: true },
            AppTab { position: 1, name: "server".into(), active: false },
        ],
        ..Default::default()
    };
    let hotspot = plugin
        .tabs_menu_hotspots()
        .into_iter()
        .find(|hotspot| matches!(hotspot.action, HotspotAction::GoToTab(1)))
        .expect("server tab hotspot");

    assert!(plugin.handle_mouse(&Mouse::LeftClick(1, hotspot.start)));
    assert_eq!(plugin.mode, Mode::HintOpen);
    assert!(plugin.status.contains("Switching to tab 2"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tabs_menu_lists_actual_tabs
```

Expected: fail because `items_line` only renders static tab operations.

- [ ] **Step 3: Render dynamic tab menu line**

Change `items_line` to delegate:

```rust
if CATEGORIES[self.category] == Category::Tabs && !self.tabs.is_empty() {
    return self.tabs_items_line();
}
```

Add:

```rust
fn tabs_items_line(&self) -> String {
    let mut parts = self
        .tabs
        .iter()
        .map(|tab| {
            let label = short_tab_name(&tab.name);
            if tab.active {
                format!("[{} {}]", tab.position + 1, label)
            } else {
                format!("{} {}", tab.position + 1, label)
            }
        })
        .collect::<Vec<_>>();
    parts.extend([
        "+ New".to_string(),
        "Rename".to_string(),
        "Close...".to_string(),
        "Prev".to_string(),
        "Next".to_string(),
    ]);
    parts.join("  |  ")
}
```

Update `push_styled_items_line` similarly so dynamic tab labels are styled and the active tab is selected.

Add dynamic tab-menu hotspots:

```rust
fn tabs_menu_hotspots(&self) -> Vec<Hotspot> {
    let line = self.tabs_items_line();
    let mut hotspots = Vec::new();
    for tab in &self.tabs {
        let label = if tab.active {
            format!("[{} {}]", tab.position + 1, short_tab_name(&tab.name))
        } else {
            format!("{} {}", tab.position + 1, short_tab_name(&tab.name))
        };
        if let Some(start) = line.find(&label) {
            hotspots.push(Hotspot {
                start: STATUS_ROW_X + start,
                end: STATUS_ROW_X + start + label.chars().count(),
                action: HotspotAction::GoToTab(tab.position),
            });
        }
    }
    for (label, action) in [
        ("+ New", HotspotAction::NewTab),
        ("Prev", HotspotAction::PrevTab),
        ("Next", HotspotAction::NextTab),
    ] {
        if let Some(start) = line.find(label) {
            hotspots.push(Hotspot {
                start: STATUS_ROW_X + start,
                end: STATUS_ROW_X + start + label.chars().count(),
                action,
            });
        }
    }
    hotspots
}
```

In `handle_mouse`, before the static `item_at_column` path for `Mode::MenuOpen`:

```rust
if *line == 1 && self.mode == Mode::MenuOpen && CATEGORIES[self.category] == Category::Tabs {
    if let Some(hotspot) = self
        .tabs_menu_hotspots()
        .into_iter()
        .find(|hotspot| (hotspot.start..hotspot.end).contains(column))
    {
        self.execute_hotspot(hotspot.action);
        return true;
    }
}
```

Keep `Rename` visible as a non-direct item in this task. `Close...` becomes direct in Task 7 after the shared confirmation surface is implemented and tested.

- [ ] **Step 4: Run tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tabs_menu_lists_actual_tabs
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml clicking_tabs_menu_tab_switches_to_that_tab
```

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs
git commit -m "feat: show actual tabs in app shell tabs menu"
```

## Task 7: Add Clickable Confirm Buttons

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`

- [ ] **Step 1: Write failing test for close confirmation buttons**

Add:

```rust
#[test]
fn close_confirmation_renders_clickable_cancel_and_close_buttons() {
    let plugin = NomuxAppShell {
        mode: Mode::ConfirmClosePane,
        ..Default::default()
    };

    let line = plugin.confirmation_line("Close focused pane?", "Close pane");

    assert!(line.contains("[Cancel]"));
    assert!(line.contains("[Close pane]"));
    assert!(line.contains("Enter confirms"));
}

#[test]
fn close_tab_uses_same_clickable_confirmation_surface() {
    let plugin = NomuxAppShell {
        mode: Mode::ConfirmCloseTab,
        ..Default::default()
    };

    let line = plugin.confirmation_line("Close current tab?", "Close tab");

    assert!(line.contains("[Cancel]"));
    assert!(line.contains("[Close tab]"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml close_confirmation_renders
```

Expected: fail because `confirmation_line` does not exist.

- [ ] **Step 3: Implement confirmation line and hotspots**

Add:

```rust
fn confirmation_line(&self, prompt: &str, destructive_label: &str) -> String {
    format!("{prompt}  [Cancel]  [{destructive_label}]  Enter confirms, Esc cancels")
}
```

Use it for `Mode::ConfirmClosePane`:

```rust
Mode::ConfirmClosePane => self.confirmation_line("Close focused pane?", "Close pane")
Mode::ConfirmCloseTab => self.confirmation_line("Close current tab?", "Close tab")
```

Add `Mode::ConfirmCloseTab` and `MenuAction::CloseTabConfirm`. Wire Tabs menu `Close...` to `MenuAction::CloseTabConfirm`.

Add `HotspotAction::CloseTab`, include `("Close...", HotspotAction::CloseTab)` in `tabs_menu_hotspots`, and handle it in `execute_hotspot`:

```rust
HotspotAction::CloseTab => self.execute(MenuAction::CloseTabConfirm),
```

Add status-row hotspot handling for `[Cancel]` and `[Close]` in confirmation mode:

```rust
if *line == 1 && self.mode == Mode::ConfirmClosePane {
    let prompt = self.confirmation_line("Close focused pane?", "Close pane");
    if within_label(&prompt, "[Cancel]", *column) {
        self.mode = Mode::Idle;
        self.status = "Close cancelled.".to_string();
        return true;
    }
    if within_label(&prompt, "[Close pane]", *column) {
        self.execute(MenuAction::ClosePaneConfirm);
        return true;
    }
}
if *line == 1 && self.mode == Mode::ConfirmCloseTab {
    let prompt = self.confirmation_line("Close current tab?", "Close tab");
    if within_label(&prompt, "[Cancel]", *column) {
        self.mode = Mode::Idle;
        self.status = "Close cancelled.".to_string();
        return true;
    }
    if within_label(&prompt, "[Close tab]", *column) {
        self.execute(MenuAction::CloseTabConfirm);
        return true;
    }
}
```

Implement tab close dispatch:

```rust
MenuAction::CloseTabConfirm if self.mode != Mode::ConfirmCloseTab => {
    self.mode = Mode::ConfirmCloseTab;
    self.status = self.confirmation_line("Close current tab?", "Close tab");
}
MenuAction::CloseTabConfirm => {
    if let Some(position) = self.active_tab_position {
        dispatch_close_tab(position);
        self.hint("Close tab dispatched.");
    } else {
        self.hint("No active tab known.");
    }
}
```

Add dispatch:

```rust
#[cfg(not(test))]
fn dispatch_close_tab(position: usize) {
    // CloseTabWithIndex expects the zero-based TabInfo.position.
    close_tab_with_index(position);
}

#[cfg(test)]
fn dispatch_close_tab(_position: usize) {}
```

Add helper:

```rust
fn within_label(line: &str, label: &str, column: usize) -> bool {
    line.find(label)
        .map(|start| (start..start + label.chars().count()).contains(&column))
        .unwrap_or(false)
}
```

- [ ] **Step 4: Run tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml close_confirmation_renders
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml close_tab_uses_same_clickable_confirmation_surface
```

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs
git commit -m "feat: add clickable app shell confirmations"
```

## Task 8: Contextual Help And Documentation

**Files:**
- Modify: `plugins/nomux-app-shell/src/main.rs`
- Modify: `plugins/nomux-app-shell/README.md`
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Write failing test for contextual help**

Add:

```rust
#[test]
fn help_text_prioritizes_tabs_when_multiple_tabs_exist() {
    let plugin = NomuxAppShell {
        tabs: vec![
            AppTab { position: 0, name: "shell".into(), active: true },
            AppTab { position: 1, name: "server".into(), active: false },
        ],
        ..Default::default()
    };

    let help = plugin.contextual_help_text();

    assert!(help.contains("Click a tab"));
    assert!(help.contains("+ Tab"));
    assert!(help.contains("Layout"));
    assert!(help.contains("Leave F10"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml help_text_prioritizes_tabs
```

Expected: fail because `contextual_help_text` does not exist.

- [ ] **Step 3: Implement contextual help**

Add:

```rust
fn contextual_help_text(&self) -> String {
    if self.tabs.len() > 1 {
        "Click a tab to switch. + Tab opens a tab. Layout changes pane shape. Leave F10 keeps the workspace running.".to_string()
    } else if self.mode == Mode::MenuOpen {
        "Arrows move. Enter selects. Esc closes menu. Click menu items when focused.".to_string()
    } else {
        "Menu Alt+M. Split from Pane. Layout has 2 columns, 2 rows, 2x2, reset. Leave F10 keeps work running.".to_string()
    }
}
```

Change `MenuAction::Help`:

```rust
MenuAction::Help => {
    let help = self.contextual_help_text();
    self.hint(&help);
}
```

- [ ] **Step 4: Update README**

In `plugins/nomux-app-shell/README.md`, update Scope to include:

```markdown
- subscribes to live tab and pane state,
- shows a persistent tab strip when more than one tab exists,
- lets users click visible tabs, `+ Tab`, `Prev`, `Next`, and `Leave F10`,
- exposes direct layout actions for `2 columns`, `2 rows`, `2x2 grid`, and `Reset`,
- uses "Leave running" language for detach semantics.
```

In Runtime Validation, add:

```markdown
Live attached validation must specifically check: workspace name visibility, one-tab status, tab strip visibility after opening multiple tabs, tab overflow behavior, clicking tabs, clicking `+ Tab`, direct layout actions, reset layout, non-normal mode display, workspace picker switch/new/refresh controls, leave/reconnect wording, and confirmation buttons.
```

- [ ] **Step 5: Append validation-log entry**

Append:

```markdown
## 2026-06-03 App Shell UX Plan

Planned changes:

- Subscribe to TabUpdate, PaneUpdate, and ModeUpdate.
- Pass the generated workspace name into the plugin and show it when known.
- Show persistent tab strip when multiple tabs exist.
- Make tabs, + Tab, Prev, Next, and Leave visible/clickable.
- Replace layout hint with direct 2 columns, 2 rows, 2x2 grid, and Reset actions.
- Rename detach-facing UI to Leave running.
- Make Switch workspace open a compact running/recent workspace picker with Switch, New, Refresh, Prev, and Next controls.
- Show non-normal Zellij mode in the status row without cluttering normal mode.
- Add clickable pane/tab confirmation buttons and contextual help.

Validation required after implementation:

- Automated plugin tests.
- CLI layout reset test.
- Rebuilt and installed WASM.
- Live attached terminal test for workspace label, tab visibility, mouse clicks, workspace picker actions, layout changes, reset, leave/reconnect, resize behavior, and copy behavior.
```

- [ ] **Step 6: Run docs and plugin tests**

Run:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo test --test cli_smoke layout_action_applies_reset_simple_layout_to_active_tab
```

Expected: pass.

- [ ] **Step 7: Commit**

```bash
git add plugins/nomux-app-shell/src/main.rs plugins/nomux-app-shell/README.md docs/validation-log.md
git commit -m "docs: describe app shell ux validation"
```

## Task 9: Build, Install, And Validate

**Files:**
- Modify only if needed after validation:
  - `plugins/nomux-app-shell/src/main.rs`
  - `plugins/nomux-app-shell/README.md`
  - `docs/validation-log.md`

- [ ] **Step 1: Run full automated checks**

Run:

```bash
cargo fmt --check
cargo test
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
```

Expected:

- `cargo fmt --check`: exit 0.
- `cargo test`: all tests pass.
- plugin tests: all tests pass.
- release WASM build: exit 0, no warnings.

- [ ] **Step 2: Install rebuilt plugin**

Run:

```bash
install -m 644 plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm /home/os/.local/share/nomux/plugins/nomux_app_shell.wasm
nomux doctor
```

Expected:

- `nomux doctor` says plugin artifact is found.

- [ ] **Step 3: Create fresh validation workspace**

Run:

```bash
nomux new ux-test
```

Expected:

- Top app shell renders in two rows.
- If only one tab exists, row 2 shows `ux-test` when context was provided, pane count, focused pane title when known, `Menu Alt+M`, `Help F1`, and `Leave F10`.
- If Zellij is in a non-normal mode such as Resize, row 2 shows that mode; normal mode stays uncluttered.

- [ ] **Step 4: Validate tabs live**

Inside `ux-test`:

1. Use the Tabs menu or click `+ Tab`.
2. Confirm row 2 changes to a persistent tab strip.
3. Click tab 1 and tab 2.
4. Confirm active tab highlight changes.
5. Click `Prev` and `Next`.

Record in `docs/validation-log.md`:

```markdown
Observed:

- Multiple tabs were visible in row 2.
- Active tab highlight changed when switching.
- Clicked tab labels switched tabs.
- `+ Tab`, `Prev`, and `Next` worked or failure was recorded.
- Long/many tab names collapsed without overflowing the row.
```

- [ ] **Step 5: Validate layouts**

Inside `ux-test`:

1. Open Layout menu.
2. Click `2 columns`.
3. Click `2 rows`.
4. Click `2x2 grid`.
5. Click `Reset`.

Record:

```markdown
Observed:

- Layout menu showed direct common layouts.
- Direct layout actions changed pane shape or produced an actionable failure.
- Reset returned to simple/default layout or produced an actionable failure.
```

- [ ] **Step 6: Validate session language and leave**

Inside `ux-test`:

1. Open Session menu.
2. Confirm labels say `Switch workspace`, `New workspace`, and `Leave running`.
3. Click `Switch workspace`.
4. Confirm the picker shows running/recent workspaces with `[Switch]`, `[Prev]`, `[Next]`, `[New]`, and `[Refresh]`.
5. Click `[Refresh]`.
6. Click `[New]` and confirm the picker reloads after creating a detached workspace.
7. Click `Leave running` or press `F10`.
8. Run `nomux` from a normal terminal to reconnect.

Record:

```markdown
Observed:

- Visible UI used Leave running wording.
- Switch workspace opened a compact picker of running/recent workspaces.
- Picker click targets worked or failures were recorded.
- New workspace was created detached; it did not nest an attach inside the current workspace.
- Leaving did not kill the workspace.
- Bare nomux reconnected or showed the chooser with ux-test visible.
```

- [ ] **Step 7: Clean validation workspace**

Run:

```bash
nomux kill ux-test --yes
nomux sessions
```

Expected:

- `ux-test` is gone.
- Existing user workspaces are not removed.

- [ ] **Step 8: Commit validation updates**

```bash
git add docs/validation-log.md
git commit -m "docs: record app shell ux validation"
```

## Final Verification Checklist

- [ ] Row 2 adapts: one-tab status vs multi-tab strip.
- [ ] Row 2 shows a real workspace name when layout configuration provides it.
- [ ] Tabs are visible whenever 2+ tabs exist.
- [ ] Active tab is highlighted.
- [ ] Click tab switches tabs.
- [ ] Too many tabs collapse to an active-tab summary without overflowing the row.
- [ ] `+ Tab`, `Prev`, `Next`, and `Leave F10` are visible in multi-tab state.
- [ ] Tabs menu shows actual tabs plus tab operations.
- [ ] Tabs menu click targets switch tabs and dispatch `+ New`, `Prev`, `Next`, and guarded `Close...`.
- [ ] Layout menu directly exposes `2 columns`, `2 rows`, `2x2 grid`, `Reset`.
- [ ] Layout bridge reports success or actionable failure.
- [ ] Layout reset/simple CLI fallback works.
- [ ] Session menu says `Switch workspace`, `New workspace`, `Leave running`.
- [ ] Switch workspace opens a compact running/recent workspace picker.
- [ ] Workspace picker exposes clickable `[Switch]`/`[Clean up]`, `[Prev]`, `[Next]`, `[New]`, and `[Refresh]`.
- [ ] Stale workspace rows are not silently deleted; they show a cleanup path.
- [ ] `New workspace` from the plugin creates a detached workspace and reloads the session picker instead of nesting an attach.
- [ ] Pane count and active pane title are shown when known.
- [ ] Non-normal Zellij modes are visible without cluttering normal mode.
- [ ] Confirmation mode has clickable `[Cancel]`, `[Close pane]`, and `[Close tab]` where relevant.
- [ ] Contextual help reflects current state.
- [ ] Plugin tests pass.
- [ ] Main `cargo test` passes.
- [ ] WASM release build passes.
- [ ] Rebuilt plugin is installed locally.
- [ ] Live attached validation has been recorded.

## Self-Review

- Spec coverage: This plan covers workspace context, persistent tabs, tab operations, direct layouts including reset, bridge result feedback, session wording, running/recent workspace picker, stale workspace handling, detached workspace creation, pane/status/mode visibility, clickable confirmations, contextual help, build/install, and validation.
- Placeholder scan: No unresolved placeholder markers or open-ended "add tests" steps remain; every task has concrete test snippets and commands.
- Type consistency: `AppTab`, `Hotspot`, `HotspotAction`, `idle_status_text`, `status_hotspots`, and layout action names are introduced before later tasks use them.
- Scope control: The plan intentionally avoids real dropdown overlays and keeps the plugin to two rows.
