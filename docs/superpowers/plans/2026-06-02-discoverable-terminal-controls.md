# Discoverable Terminal Controls Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make NoMux controls match the product promise: easy, visible terminal multiplexing for users who do not remember multiplexer shortcuts.

**Architecture:** Keep NoMux keyboard-first because that is the most reliable terminal interface, but make the visible controls understandable, add one-step layout actions for common pane grids, and wire mouse support through Zellij where the terminal/backend can provide it. Do not claim clickable NoMux status-bar buttons until NoMux has a real TUI/plugin/event receiver.

**Tech Stack:** Rust CLI, Clap, existing NoMux config model, generated Zellij KDL config, generated built-in Zellij layouts, integration tests with fake Zellij scripts.

---

## Current Findings

The current status/action bar is too compressed:

```text
NoMux: F2 New * F3 R * F4 D * F5 Ren * F7 Next * F8 Zoom * F6 Close * F10 Detach
```

Problems:

- `F3 R`, `F4 D`, and `F5 Ren` are abbreviations, so the bar still feels like a secret shortcut language.
- There is no visible way to create a common `2x1`, `1x2`, or `2x2` layout in one step.
- Pane selection is only visibly exposed as `F7 Next`; directional movement exists in CLI actions but not in the visible key model.
- `F6 Close` looks as harmless as focus or zoom even though it can terminate the command in the focused pane.
- `mouse = "auto" | "enabled" | "disabled"` exists in config, but generated Zellij config does not currently apply it.
- Mouse support can be supported for backend pane interactions, but not for clicking text in the current static action bar.

## Visual Design Decision

NoMux should not use only plain text separated by `|` as its primary visual
language. That is acceptable as a fallback, but by itself it still reads like a
developer cheat sheet. NoMux should feel like a small remote control for
terminal workspaces.

Use this hierarchy:

- Persistent control bar: compact, single- or two-line, mostly text, with clear
  labels and mild visual separation.
- Help and layout menus: boxed terminal panels with a title, grouped choices,
  and an obvious cancel/exit instruction.
- ASCII fallback: plain `|` separators and words for terminals that cannot
  render Unicode box drawing or arrows.

Default full control bar:

```text
NoMux dev | 3 panes | F1 Help | F2 New Pane | F3 Split -> | F4 Split v | Alt+Arrows Focus | F9 Layouts | F10 Leave
```

Unicode/full-width visual bar:

```text
┌ NoMux: dev ─ 3 panes ───────────────────────────────────────────────┐
│ F1 Help  F2 New Pane  F3 Split →  F4 Split ↓  Alt+Arrows Focus       │
│ F8 Zoom  F9 Layouts  F10 Leave                                      │
└──────────────────────────────────────────────────────────────────────┘
```

ASCII fallback:

```text
NoMux dev | 3 panes | F1 Help | F3 Split Right | F9 Layouts | F10 Leave
```

The boxed version is for generated help/menu panes. The persistent bar may use
the compact version to avoid stealing vertical space.

## Mouse Support Decision

Mouse can be supported in a scoped, honest way.

Supported:

- Enable or disable Zellij mouse handling from NoMux config using `mouse_mode true` or `mouse_mode false`.
- Prefer click-to-focus behavior when the backend/terminal supports it.
- Let users resize/select panes using Zellij's native mouse behavior when available.
- Explain that holding Shift lets the terminal handle selection/copy when Zellij mouse mode captures mouse events.

Not supported in this phase:

- Clickable NoMux action-bar text. The current bar is static terminal output in a pane; it does not receive mouse click events.
- A mouse-driven command palette. That requires a Zellij plugin, a persistent TUI pane, or another event receiver.

References:

- Zellij supports configurable keybindings and actions such as `NewPane`, `MoveFocus`, `Run`, `Detach`, `ToggleMouseMode`, and `OverrideLayout`: https://zellij.dev/documentation/keybindings-possible-actions.html
- Zellij supports `mouse_mode` and notes mouse/copy tradeoffs: https://zellij.dev/documentation/options
- Zellij compatibility docs describe using Shift to let the terminal handle selection/copy when mouse mode is active: https://zellij.dev/documentation/compatibility.html

## Target User Flow

### Starting Or Reconnecting

`nomux` remains the entry point:

```text
NoMux workspaces
dev       running  4 panes  editor, server, tests, actions
monitor   running  2 panes  logs, actions

Attach: nomux attach dev
New:    nomux new app
```

First run, with no workspaces, should be onboarding rather than an empty table:

```text
NoMux keeps terminal workspaces running.

Start:
  nomux new dev

Later:
  nomux
  nomux attach dev

Inside a workspace:
  F1 Help    F9 Layouts    F10 Leave
```

### Inside A Workspace

Default full-width bar:

```text
NoMux dev | 3 panes | F1 Help | F2 New | F3 Split Right | F4 Split Down | Alt+Arrows Focus | F8 Zoom | F9 Layout | F10 Leave
```

Compact bar:

```text
NoMux | F1 Help | F3 Split | Alt+Arrows Focus | F9 Layout | F10 Leave
```

Very narrow bar:

```text
NoMux | F1 Help | F10 Leave
```

Terminology:

- Use `Leave` in the bar for normal users.
- Keep `detach` in detailed docs and CLI help because it is the correct terminal-multiplexer term.
- Use `Close Pane` or `F6 Close Pane...` and mark it dangerous in help.

### Common Layouts

User should be able to create common shapes without thinking in multiplexer primitives:

```text
┌ NoMux Layouts ─────────────────────┐
│ Choose a layout                    │
│                                    │
│ 1  Side by side      2 panes       │
│ 2  Stacked           2 panes       │
│ 4  Grid              4 panes       │
│                                    │
│ Esc Cancel                         │
└────────────────────────────────────┘
```

Equivalent CLI:

```bash
nomux action layout 2x1
nomux action layout 1x2
nomux action layout 2x2
```

### Pane Selection

Primary:

```text
Alt+Left / Alt+Right / Alt+Up / Alt+Down
```

Fallback:

```text
F7 Focus Next
```

Mouse:

```text
Click panes to focus when mouse is enabled and supported by the terminal/backend.
Hold Shift when selecting/copying terminal text.
```

### Help Panel

`F1 Help` should open a boxed help panel that names safe and dangerous actions
separately:

```text
┌ NoMux Help ─────────────────────────────────────────────┐
│ Common actions                                          │
│ F2 New Pane       F3 Split Right    F4 Split Down       │
│ Alt+Arrow Focus   F7 Focus Next     F8 Zoom             │
│ F9 Layouts        F10 Leave Running                     │
│                                                         │
│ Dangerous                                               │
│ F6 Close Pane may terminate the command in that pane.   │
│                                                         │
│ Mouse                                                   │
│ Click panes to focus when mouse is enabled.             │
│ Hold Shift to select/copy terminal text.                │
└─────────────────────────────────────────────────────────┘
```

### Compatibility Fallback

If F-keys, Alt+Arrow, or mouse do not work in a terminal, SSH session, or nested
multiplexer, help should always point to command fallbacks:

```text
F-keys not working?
  nomux help terminal
  nomux action split-right
  nomux action split-down
  nomux action focus-next
```

## File Structure

- Modify `src/control/render.rs`: render clearer labels, contextual workspace/pane summary, and width-aware variants.
- Create `src/control/panels.rs`: render boxed help and layout panels with Unicode and ASCII modes.
- Modify `src/control/actions.rs`: add clearer action labels and layout action model.
- Modify `src/control/executor.rs`: execute layout actions or return precise unsupported messages.
- Modify `src/backend/mod.rs`: add backend operations for directional focus and layout application if needed.
- Modify `src/backend/zellij.rs`: add Zellij calls for layout application if supported through CLI; otherwise keep keybinding-only layout application in generated KDL.
- Modify `src/layouts.rs`: generate richer NoMux Zellij config, mouse options, directional focus keys, F1 help, F9 layout menu support, and quick layout files.
- Modify `src/cli.rs`: pass loaded config into Zellij config materialization, add `nomux action layout`, improve help topics.
- Modify `src/config.rs`: keep current mouse enum, add validation/doc coverage for action bar mode if introduced.
- Modify `README.md`: update controls, layout, and mouse sections.
- Modify `tests/control_executor.rs`: unit-test bar rendering and action behavior.
- Create `tests/control_panels.rs`: unit-test boxed panel rendering, ASCII fallback, and width constraints.
- Modify `tests/layout_resolution.rs`: test generated KDL for new keys, mouse settings, and layout files.
- Modify `tests/cli_smoke.rs`: test help output, action bar output, and new action CLI.

---

## Phase 1: Make The Existing Bar Understandable

### Task 1: Replace Abbreviations With Clear Labels

**Files:**
- Modify: `src/control/render.rs`
- Test: `tests/control_executor.rs`
- Test: `tests/cli_smoke.rs`
- Docs: `README.md`

- [ ] **Step 1: Write failing render tests**

Add assertions to `tests/control_executor.rs::action_bar_shortens_to_fit_width_and_ascii_mode`:

```rust
assert!(default_width.contains("F3 Split Right"));
assert!(default_width.contains("F4 Split Down"));
assert!(default_width.contains("F5 Rename"));
assert!(default_width.contains("F10 Leave"));
assert!(!default_width.contains("F3 R"));
assert!(!default_width.contains("F4 D"));
assert!(!default_width.contains("F5 Ren"));
assert!(!default_width.contains("F10 Detach"));
```

Run:

```bash
cargo test --test control_executor action_bar_shortens_to_fit_width_and_ascii_mode
```

Expected: fails because current labels are abbreviated.

- [ ] **Step 2: Update `short_label`**

Change `src/control/render.rs` labels:

```rust
fn short_label(label: &str) -> &str {
    match label {
        "New shell" => "F2 New Pane",
        "Split right" => "F3 Split Right",
        "Split down" => "F4 Split Down",
        "Focus next" => "F7 Focus Next",
        "Zoom pane" => "F8 Zoom",
        "Resize pane" => "Resize",
        "Close pane" => "F6 Close Pane",
        "Rename pane" => "F5 Rename",
        "Detach" => "F10 Leave",
        "Help" => "F1 Help",
        other => other,
    }
}
```

- [ ] **Step 3: Run focused tests**

```bash
cargo test --test control_executor action_bar_shortens_to_fit_width_and_ascii_mode
cargo test --test cli_smoke action_bar_renders_discoverable_actions
```

Expected: pass after updating existing expected strings.

- [ ] **Step 4: Update docs**

Update README control examples to prefer:

```text
F1 Help   F2 New Pane   F3 Split Right   F4 Split Down   F7 Focus Next   F8 Zoom   F10 Leave
```

- [ ] **Step 5: Commit**

```bash
git add src/control/render.rs tests/control_executor.rs tests/cli_smoke.rs README.md
git commit -m "docs: clarify visible workspace controls"
```

---

## Phase 2: Add Visual Panels And Onboarding

### Task 2: Add Boxed Help And Layout Panel Renderers

**Files:**
- Create: `src/control/panels.rs`
- Modify: `src/control/mod.rs`
- Test: `tests/control_panels.rs`

- [ ] **Step 1: Write failing panel tests**

Create `tests/control_panels.rs`:

```rust
use nomux::control::panels::{render_help_panel, render_layout_panel, PanelGlyphMode};

#[test]
fn help_panel_uses_boxed_unicode_layout() {
    let panel = render_help_panel(PanelGlyphMode::Unicode);

    assert!(panel.contains("┌ NoMux Help"));
    assert!(panel.contains("Common actions"));
    assert!(panel.contains("F2 New Pane"));
    assert!(panel.contains("F9 Layouts"));
    assert!(panel.contains("F10 Leave Running"));
    assert!(panel.contains("Dangerous"));
    assert!(panel.contains("F6 Close Pane may terminate"));
    assert!(panel.contains("Hold Shift"));
    assert!(panel.contains("└"));
}

#[test]
fn layout_panel_uses_boxed_unicode_layout() {
    let panel = render_layout_panel(PanelGlyphMode::Unicode);

    assert!(panel.contains("┌ NoMux Layouts"));
    assert!(panel.contains("Choose a layout"));
    assert!(panel.contains("1  Side by side"));
    assert!(panel.contains("2  Stacked"));
    assert!(panel.contains("4  Grid"));
    assert!(panel.contains("Esc Cancel"));
}

#[test]
fn panels_have_ascii_fallback() {
    let help = render_help_panel(PanelGlyphMode::Ascii);
    let layouts = render_layout_panel(PanelGlyphMode::Ascii);

    assert!(help.contains("+ NoMux Help"));
    assert!(help.contains("| Common actions"));
    assert!(!help.contains("┌"));
    assert!(layouts.contains("+ NoMux Layouts"));
    assert!(!layouts.contains("┌"));
}
```

Run:

```bash
cargo test --test control_panels
```

Expected: fails because `src/control/panels.rs` does not exist.

- [ ] **Step 2: Implement panel renderer module**

Create `src/control/panels.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelGlyphMode {
    Unicode,
    Ascii,
}

pub fn render_help_panel(glyphs: PanelGlyphMode) -> String {
    match glyphs {
        PanelGlyphMode::Unicode => [
            "┌ NoMux Help ─────────────────────────────────────────────┐",
            "│ Common actions                                          │",
            "│ F2 New Pane       F3 Split Right    F4 Split Down       │",
            "│ Alt+Arrow Focus   F7 Focus Next     F8 Zoom             │",
            "│ F9 Layouts        F10 Leave Running                     │",
            "│                                                         │",
            "│ Dangerous                                               │",
            "│ F6 Close Pane may terminate the command in that pane.   │",
            "│                                                         │",
            "│ Mouse                                                   │",
            "│ Click panes to focus when mouse is enabled.             │",
            "│ Hold Shift to select/copy terminal text.                │",
            "└─────────────────────────────────────────────────────────┘",
        ]
        .join("\n"),
        PanelGlyphMode::Ascii => [
            "+ NoMux Help --------------------------------------------+",
            "| Common actions                                         |",
            "| F2 New Pane       F3 Split Right    F4 Split Down      |",
            "| Alt+Arrow Focus   F7 Focus Next     F8 Zoom            |",
            "| F9 Layouts        F10 Leave Running                    |",
            "|                                                        |",
            "| Dangerous                                              |",
            "| F6 Close Pane may terminate the command in that pane.  |",
            "|                                                        |",
            "| Mouse                                                  |",
            "| Click panes to focus when mouse is enabled.            |",
            "| Hold Shift to select/copy terminal text.               |",
            "+--------------------------------------------------------+",
        ]
        .join("\n"),
    }
}

pub fn render_layout_panel(glyphs: PanelGlyphMode) -> String {
    match glyphs {
        PanelGlyphMode::Unicode => [
            "┌ NoMux Layouts ─────────────────────┐",
            "│ Choose a layout                    │",
            "│                                    │",
            "│ 1  Side by side      2 panes       │",
            "│ 2  Stacked           2 panes       │",
            "│ 4  Grid              4 panes       │",
            "│                                    │",
            "│ Esc Cancel                         │",
            "└────────────────────────────────────┘",
        ]
        .join("\n"),
        PanelGlyphMode::Ascii => [
            "+ NoMux Layouts --------------------+",
            "| Choose a layout                   |",
            "|                                   |",
            "| 1  Side by side      2 panes      |",
            "| 2  Stacked           2 panes      |",
            "| 4  Grid              4 panes      |",
            "|                                   |",
            "| Esc Cancel                        |",
            "+-----------------------------------+",
        ]
        .join("\n"),
    }
}
```

- [ ] **Step 3: Export the module**

Modify `src/control/mod.rs`:

```rust
pub mod actions;
pub mod executor;
pub mod panels;
pub mod render;
```

- [ ] **Step 4: Run tests**

```bash
cargo test --test control_panels
```

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add src/control/panels.rs src/control/mod.rs tests/control_panels.rs
git commit -m "feat: render boxed control panels"
```

### Task 3: Add First-Run Onboarding Copy

**Files:**
- Modify: `src/cli.rs`
- Test: `tests/cli_smoke.rs`
- Docs: `README.md`

- [ ] **Step 1: Write failing first-run test**

Update `tests/cli_smoke.rs::default_command_lists_single_running_workspace_when_not_a_terminal` or add a focused test for no sessions:

```rust
#[test]
fn default_empty_state_shows_onboarding_workflow() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .assert()
        .success()
        .stdout(contains("NoMux keeps terminal workspaces running"))
        .stdout(contains("Start:"))
        .stdout(contains("nomux new dev"))
        .stdout(contains("Later:"))
        .stdout(contains("F1 Help"))
        .stdout(contains("F9 Layouts"))
        .stdout(contains("F10 Leave"));
}
```

Run:

```bash
cargo test --test cli_smoke default_empty_state_shows_onboarding_workflow
```

Expected: fails because the current start screen does not include this copy.

- [ ] **Step 2: Update start screen**

Modify `src/cli.rs::print_start_screen` to include:

```rust
println!("NoMux keeps terminal workspaces running.");
println!();
println!("Start:");
println!("  nomux new dev");
println!();
println!("Later:");
println!("  nomux");
println!("  nomux attach dev");
println!();
println!("Inside a workspace:");
println!("  F1 Help    F9 Layouts    F10 Leave");
```

Keep any existing useful creation commands below this onboarding block.

- [ ] **Step 3: Run focused test**

```bash
cargo test --test cli_smoke default_empty_state_shows_onboarding_workflow
```

Expected: pass.

- [ ] **Step 4: Commit**

```bash
git add src/cli.rs tests/cli_smoke.rs README.md
git commit -m "docs: add first-run workspace onboarding"
```

---

## Phase 3: Add Help And Directional Focus Keys

### Task 4: Add F1 Help And Alt+Arrow Focus Bindings

**Files:**
- Modify: `src/layouts.rs`
- Modify: `src/cli.rs`
- Test: `tests/layout_resolution.rs`
- Test: `tests/cli_smoke.rs`
- Docs: `README.md`

- [ ] **Step 1: Write failing layout config tests**

Update `tests/layout_resolution.rs::zellij_config_materializes_nomux_function_key_bindings`:

```rust
assert!(config.contains("bind \"F1\""));
assert!(config.contains("Run \"nomux\" \"action\" \"help\""));
assert!(config.contains("bind \"Alt Left\" { MoveFocus \"Left\"; }"));
assert!(config.contains("bind \"Alt Right\" { MoveFocus \"Right\"; }"));
assert!(config.contains("bind \"Alt Up\" { MoveFocus \"Up\"; }"));
assert!(config.contains("bind \"Alt Down\" { MoveFocus \"Down\"; }"));
```

Run:

```bash
cargo test --test layout_resolution zellij_config_materializes_nomux_function_key_bindings
```

Expected: fails because F1 and Alt+Arrow bindings are not generated.

- [ ] **Step 2: Add bindings in generated Zellij config**

Change `NOMUX_ZELLIJ_CONFIG` in `src/layouts.rs` to include:

```kdl
bind "F1" {
    Run "nomux" "action" "help" {
        floating true
        width "80%"
        height "70%"
        name "NoMux Help"
    }
}
bind "Alt Left" { MoveFocus "Left"; }
bind "Alt Right" { MoveFocus "Right"; }
bind "Alt Up" { MoveFocus "Up"; }
bind "Alt Down" { MoveFocus "Down"; }
```

Keep `F7 FocusNextPane` as fallback.

- [ ] **Step 3: Update `nomux help actions`**

In `src/cli.rs::print_help_topic`, update the action help copy:

```rust
println!("  F1 help, F2 new pane, F3 split right, F4 split down");
println!("  Alt+Arrows focus panes, F7 focus next fallback");
println!("  F8 zoom, F10 leave workspace running");
println!("  F6 close pane is destructive; use with care");
println!("  F-keys not working? Run `nomux help terminal` for fallbacks.");
```

- [ ] **Step 4: Run focused tests**

```bash
cargo test --test layout_resolution zellij_config_materializes_nomux_function_key_bindings
cargo test --test cli_smoke contextual_help_actions_and_commands_are_discoverable
```

Expected: pass after updating expected help text.

- [ ] **Step 5: Update terminal fallback help**

In `src/cli.rs::print_help_topic`, update the `terminal` topic to include:

```rust
println!("F-keys or Alt+Arrows not working?");
println!("  nomux action split-right");
println!("  nomux action split-down");
println!("  nomux action focus-next");
println!("  nomux action focus left");
println!("Mouse enabled?");
println!("  Click panes to focus when supported.");
println!("  Hold Shift to select/copy terminal text.");
```

Run:

```bash
cargo test --test cli_smoke contextual_help_terminal_fallbacks_are_discoverable
```

Expected: pass after updating expected fallback strings.

- [ ] **Step 6: Commit**

```bash
git add src/layouts.rs src/cli.rs tests/layout_resolution.rs tests/cli_smoke.rs README.md
git commit -m "feat: add visible help and directional focus controls"
```

---

## Phase 4: Add One-Step Common Layouts

### Task 5: Generate Quick Layout Files

**Files:**
- Modify: `src/layouts.rs`
- Test: `tests/layout_resolution.rs`

- [ ] **Step 1: Add failing quick-layout materialization test**

Add test:

```rust
#[test]
fn quick_layouts_are_materialized_into_nomux_home() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());

    let quick = layouts::materialize_quick_layouts(&paths).unwrap();

    assert!(quick.side_by_side.ends_with("quick-2x1.kdl"));
    assert!(quick.stacked.ends_with("quick-1x2.kdl"));
    assert!(quick.grid.ends_with("quick-2x2.kdl"));

    let grid = std::fs::read_to_string(&quick.grid).unwrap();
    assert!(grid.contains("retain_existing_terminal_panes"));
    assert!(grid.contains("pane split_direction=\"vertical\""));
    assert!(grid.contains("pane split_direction=\"horizontal\""));
}
```

Run:

```bash
cargo test --test layout_resolution quick_layouts_are_materialized_into_nomux_home
```

Expected: fails because `materialize_quick_layouts` does not exist.

- [ ] **Step 2: Implement quick layout materialization**

Add to `src/layouts.rs`:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickLayoutPaths {
    pub side_by_side: PathBuf,
    pub stacked: PathBuf,
    pub grid: PathBuf,
}

pub fn materialize_quick_layouts(paths: &NomuxPaths) -> anyhow::Result<QuickLayoutPaths> {
    let layout_dir = paths.home_dir.join("layouts");
    std::fs::create_dir_all(&layout_dir)?;

    let side_by_side = layout_dir.join("quick-2x1.kdl");
    let stacked = layout_dir.join("quick-1x2.kdl");
    let grid = layout_dir.join("quick-2x2.kdl");

    std::fs::write(&side_by_side, QUICK_2X1_LAYOUT)?;
    std::fs::write(&stacked, QUICK_1X2_LAYOUT)?;
    std::fs::write(&grid, QUICK_2X2_LAYOUT)?;

    Ok(QuickLayoutPaths {
        side_by_side,
        stacked,
        grid,
    })
}
```

Define the three KDL constants with simple shell panes and the existing NoMux action-help pane.

- [ ] **Step 3: Run focused test**

```bash
cargo test --test layout_resolution quick_layouts_are_materialized_into_nomux_home
```

Expected: pass.

- [ ] **Step 4: Commit**

```bash
git add src/layouts.rs tests/layout_resolution.rs
git commit -m "feat: materialize quick workspace layouts"
```

### Task 6: Wire F9 Layout Menu To Quick Layouts

**Files:**
- Modify: `src/layouts.rs`
- Modify: `tests/layout_resolution.rs`
- Docs: `README.md`

- [ ] **Step 1: Write failing F9 config test**

Add assertions:

```rust
assert!(config.contains("bind \"F9\""));
assert!(config.contains("NoMux Layouts"));
assert!(config.contains("quick-2x1.kdl"));
assert!(config.contains("quick-1x2.kdl"));
assert!(config.contains("quick-2x2.kdl"));
```

Run:

```bash
cargo test --test layout_resolution zellij_config_materializes_nomux_function_key_bindings
```

Expected: fails because F9 is not generated.

- [ ] **Step 2: Change config generation from constant to function**

Replace `NOMUX_ZELLIJ_CONFIG` with a function:

```rust
pub fn render_zellij_config(quick: &QuickLayoutPaths, mouse: MouseMode) -> String {
    format!(
        r#"mouse_mode {mouse_mode}

keybinds {{
    shared_except "locked" {{
        bind "F9" {{
            Run "sh" "-lc" "printf 'NoMux Layouts\n1 side-by-side\n2 stacked\n4 grid\nPress nomux action layout 2x2 from another pane for CLI fallback\n'; sleep 3600" {{
                floating true
                width "70%"
                height "50%"
                name "NoMux Layouts"
            }}
        }}
    }}
}}
"#,
        mouse_mode = match mouse {
            MouseMode::Disabled => "false",
            MouseMode::Auto | MouseMode::Enabled => "true",
        },
    )
}
```

Use a dedicated helper to render the full config, including F1/F2/F3/F4/F5/F6/F7/F8/F10 and Alt+Arrow bindings.

- [ ] **Step 3: Run focused tests**

```bash
cargo test --test layout_resolution
```

Expected: pass after updating tests to call the new function/materializer.

- [ ] **Step 4: Commit**

```bash
git add src/layouts.rs tests/layout_resolution.rs README.md
git commit -m "feat: expose quick layout menu"
```

---

## Phase 5: Make Mouse Config Real

### Task 7: Apply `ui.mouse` To Generated Zellij Config

**Files:**
- Modify: `src/layouts.rs`
- Modify: `src/cli.rs`
- Test: `tests/layout_resolution.rs`
- Test: `tests/cli_smoke.rs`
- Docs: `README.md`

- [ ] **Step 1: Write failing config tests**

Add tests:

```rust
#[test]
fn zellij_config_enables_mouse_by_default() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());
    let config_path = layouts::materialize_zellij_config(&paths, MouseMode::Auto).unwrap();
    let config = std::fs::read_to_string(config_path).unwrap();
    assert!(config.contains("mouse_mode true"));
}

#[test]
fn zellij_config_can_disable_mouse() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());
    let config_path = layouts::materialize_zellij_config(&paths, MouseMode::Disabled).unwrap();
    let config = std::fs::read_to_string(config_path).unwrap();
    assert!(config.contains("mouse_mode false"));
}
```

Run:

```bash
cargo test --test layout_resolution zellij_config_can_disable_mouse
```

Expected: fails until `materialize_zellij_config` accepts `MouseMode`.

- [ ] **Step 2: Pass config into Zellij config materialization**

Change `src/cli.rs`:

```rust
let zellij_config = materialize_zellij_config(
    &paths,
    config.as_ref().map(|config| config.ui.mouse.clone()).unwrap_or_default(),
)?;
```

Adjust imports to include `MouseMode` if needed.

- [ ] **Step 3: Render mouse KDL**

In `src/layouts.rs`, write:

```rust
fn zellij_mouse_value(mouse: MouseMode) -> &'static str {
    match mouse {
        MouseMode::Auto | MouseMode::Enabled => "true",
        MouseMode::Disabled => "false",
    }
}
```

Include in generated KDL:

```kdl
mouse_mode true
```

or:

```kdl
mouse_mode false
```

- [ ] **Step 4: Update help/docs**

README text:

```text
Mouse: when enabled, Zellij can handle pane focus/resize with the mouse in terminals that support it. Hold Shift when selecting or copying terminal text. NoMux action-bar labels are not clickable yet.
```

- [ ] **Step 5: Run focused tests**

```bash
cargo test --test layout_resolution
cargo test --test cli_smoke action_bar_remains_keyboard_first_when_mouse_is_disabled
```

Expected: pass.

- [ ] **Step 6: Commit**

```bash
git add src/layouts.rs src/cli.rs tests/layout_resolution.rs tests/cli_smoke.rs README.md
git commit -m "feat: apply mouse mode to nomux sessions"
```

---

## Phase 6: Make Close Pane Safer

### Task 8: Stop Presenting Close As A Normal Action

**Files:**
- Modify: `src/control/render.rs`
- Modify: `src/layouts.rs`
- Modify: `src/cli.rs`
- Test: `tests/control_executor.rs`
- Test: `tests/layout_resolution.rs`
- Docs: `README.md`

- [ ] **Step 1: Write failing render test**

Add:

```rust
assert!(default_width.contains("Close Pane..."));
```

Expected: fails because the current bar says `F6 Close`.

- [ ] **Step 2: Change label**

Render close as:

```rust
"Close pane" => "F6 Close Pane...",
```

- [ ] **Step 3: Decide F6 behavior for this release**

Use this incremental behavior:

- Keep current `CloseFocus` binding for now.
- Make docs and help explicit that it can terminate the focused command.
- Track a future Zellij plugin/TUI confirmation flow separately because direct Zellij keybinds do not provide a NoMux confirmation prompt.

- [ ] **Step 4: Update help copy**

In `nomux help actions`, add:

```rust
println!("  F6 close pane may terminate the command running there");
```

- [ ] **Step 5: Run tests**

```bash
cargo test --test control_executor
cargo test --test cli_smoke contextual_help_actions_and_commands_are_discoverable
```

Expected: pass.

- [ ] **Step 6: Commit**

```bash
git add src/control/render.rs src/layouts.rs src/cli.rs tests/control_executor.rs tests/layout_resolution.rs tests/cli_smoke.rs README.md
git commit -m "docs: mark close pane as destructive"
```

---

## Phase 7: Validate In Real Terminals

### Task 9: Extend Manual Validation For Controls And Mouse

**Files:**
- Modify: `scripts/manual/ssh_validation.md`
- Modify: `scripts/manual/validation_report.sh`
- Modify: `docs/dogfood-matrix.md`
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Add validation rows**

Add rows for:

```text
Visible controls readable
Alt+Arrow focus
F1 help
F9 layout menu
Mouse focus when enabled
Shift-copy with mouse enabled
Mouse disabled copy behavior
```

- [ ] **Step 2: Add exact manual instructions**

Add instructions:

```text
1. Start `nomux new control-validation`.
2. Confirm the action bar does not use unexplained abbreviations.
3. Press F3 and F4 and confirm the visible pane shape changes.
4. Press Alt+Arrow between panes and record whether focus moves.
5. Press F1 and confirm help opens without losing the workspace.
6. Press F9 and confirm the layout menu is readable.
7. With `mouse = "enabled"`, click panes and record whether focus changes.
8. Hold Shift and select text to confirm terminal copy still works.
9. With `mouse = "disabled"`, confirm normal terminal text selection works.
```

- [ ] **Step 3: Run release gate self-test**

```bash
scripts/manual/validation_report.sh --self-test
scripts/manual/release_gate.sh --self-test
```

Expected: both pass.

- [ ] **Step 4: Commit**

```bash
git add scripts/manual/ssh_validation.md scripts/manual/validation_report.sh docs/dogfood-matrix.md docs/validation-log.md
git commit -m "test: add discoverable controls validation"
```

---

## Logical Additions Beyond The Original Request

1. **F1 Help should exist.** A discoverable interface needs the universal help affordance.
2. **Use "Leave" in the bar, keep "detach" in detail.** Users want to leave without killing work; experts can still see the exact term.
3. **Expose Alt+Arrow focus.** Cycling with `F7` is acceptable fallback, but directional movement is the mental model users expect from pane grids.
4. **Do not overpromise mouse.** Mouse focus/resize can ride on Zellij; clickable NoMux buttons require a future event receiver.
5. **Make close visibly dangerous.** Closing panes is not equivalent to focus or zoom.
6. **Add real terminal validation.** Function keys, Alt+Arrow, and mouse behavior vary across terminals, SSH, and nested multiplexers.

## Verification Checklist

Run before claiming implementation complete:

```bash
cargo fmt --check
cargo test
scripts/manual/preflight_validation.sh --dry-run
scripts/manual/validation_report.sh --self-test
scripts/manual/release_gate.sh --self-test
```

Run in real terminals before release-ready claims:

```bash
scripts/manual/preflight_validation.sh
```

Then complete the human-attached validation rows for Linux/macOS local terminals, SSH, nested mux, small terminal, copy/scrollback, F-key behavior, Alt+Arrow behavior, and mouse behavior.

## Self-Review

- Spec coverage: Covers clearer controls, 2-pane and 4-pane layouts, pane selection, mouse support, close-pane safety, docs, and validation.
- Placeholder scan: No placeholder sections remain; each phase has concrete files, tests, and commands.
- Type consistency: Existing names are preserved where known: `MouseMode`, `materialize_zellij_config`, `render_action_bar`, `ActionCommand`, `SplitDirection`, `PaneDirection`.
- Risk: `F1` help and `F9` layout menu use Zellij `Run`/`OverrideLayout` behavior and must be validated against the installed Zellij version. If KDL syntax differs, keep the user-facing model but adjust generated KDL to the version-supported form.
