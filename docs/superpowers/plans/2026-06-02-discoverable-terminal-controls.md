# Discoverable Terminal Controls Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make NoMux controls match the product promise: easy, visible terminal multiplexing for users who do not remember multiplexer shortcuts.

**Architecture:** Keep NoMux keyboard-first because that is the most reliable terminal interface, but make the visible controls understandable, make bare interactive `nomux` the friendly app entrypoint, add one-step layout actions for common pane grids, and wire mouse support through Zellij where the terminal/backend can provide it. The static fallback strip must not look clickable; clickable menu claims are allowed only for the packaged app-shell plugin after attached Zellij validation proves keyboard and mouse delivery.

**Tech Stack:** Rust CLI, Clap, existing NoMux config model, generated Zellij KDL config, generated built-in Zellij layouts, integration tests with fake Zellij scripts.

---

## Execution Plan And Checklists

Implement this plan in order. Each task is intended to be a small independent
work packet with tests, review, and a commit before the next task starts. If
using subagents, dispatch one task per subagent and review the diff before
dispatching the next dependent task.

### Execution Order

1. **Phase 1:** make the existing action bar readable.
2. **Phase 2:** add panels, then make bare `nomux` start/attach/choose
   sensibly.
3. **Phase 3:** wire visible help and focus keys.
4. **Phase 4:** add one-step layout files, keybindings, and CLI action.
5. **Phase 5:** make mouse config real and discoverable.
6. **Phase 6:** make pane close visibly dangerous.
7. **Phase 7:** harden context, parity, recovery, and accessibility.
8. **Phase 8:** validate in real terminals and update validation records.
9. **Phase 9:** package, install locally, and update all public docs.

Do not reorder Phase 2 after Phase 3/4. The default entrypoint and chooser are
part of the main product flow and should be working before polishing in-session
controls.

### Standard Task Checklist

Run this checklist for every task:

- [ ] Read the task's file list and inspect the current code before editing.
- [ ] Write or update the named failing test first.
- [ ] Run the focused failing test and confirm the failure matches the expected
  reason.
- [ ] Implement the smallest scoped change that satisfies the test.
- [ ] Run the task's focused tests.
- [ ] Run `cargo fmt --check`; if it fails, run `cargo fmt` and rerun the check.
- [ ] Run the phase-level tests listed in the task.
- [ ] Inspect `git diff` for unrelated churn, label drift, or overbroad
  changes.
- [ ] Commit only the task's files with the task's commit message.
- [ ] Record anything not verified in the phase review notes before moving on.

### Review Checkpoint Checklist

After every task, the reviewer must check:

- [ ] The diff matches the task scope and does not silently skip required files.
- [ ] New public labels match bar, help, palette, README, and validation text.
- [ ] Non-interactive CLI behavior remains script-safe and does not block on
  stdin.
- [ ] Interactive-only behavior has either PTY smoke coverage or a manual
  validation row.
- [ ] Destructive actions still require confirmation unless the task explicitly
  says otherwise.
- [ ] Generated Zellij config remains valid for the installed Zellij version, or
  the task records the compatibility adjustment.

### Phase Implementation Checklist

Phase 1, action bar clarity:

- [ ] Task 1 replaces abbreviations with clear labels.
- [ ] Wide, compact, and narrow action bar snapshots pass.
- [ ] README examples use the exact rendered labels.

Phase 2, panels and friendly startup:

- [ ] Task 2 adds boxed help/layout renderers with Unicode and ASCII modes.
- [ ] Task 3 changes `DefaultAction::Empty` to `DefaultAction::StartNew`.
- [ ] Task 3 guards nested Zellij, non-interactive shells, backend failure, and
  stale/recovery rows.
- [ ] Task 3 reuses the same default-layout resolution path as `nomux new`.
- [ ] Task 3a adds a real line-oriented session chooser with numbered rows.
- [ ] Task 3a proves `Enter`, number, `n`, `d`, `?`, `q`, invalid input, and
  EOF behavior.
- [ ] PTY smoke proves both interactive auto-start and backend-failure refusal.

Phase 3, help and focus:

- [ ] Task 4 wires `F1` to readable help.
- [ ] Task 4 wires Alt+Arrow focus bindings.
- [ ] `nomux help terminal` documents fallbacks for broken keys.

Phase 4, common layouts:

- [ ] Task 5 materializes quick layout files.
- [ ] Task 6 exposes `F9` layout help and Alt+1/2/4 layout keys.
- [ ] Task 7 implements `nomux action layout 2x1|1x2|2x2`.
- [ ] Real Zellij validation confirms layout application keeps existing panes.

Phase 5, mouse:

- [ ] Task 8 applies `ui.mouse` to generated Zellij `mouse_mode`.
- [ ] Task 8 wires `F12` toggle where Zellij supports it.
- [ ] Task 8a explains mouse mode, Shift-copy, click focus, border drag, wheel
  behavior, and fallbacks.
- [ ] Mouse-enabled and mouse-disabled workflows are both validated.

Phase 6, safer close:

- [ ] Task 9 changes visible close labels to communicate danger.
- [ ] CLI close still requires `--yes`.
- [ ] Help explains pane close can terminate the command in that pane.

Phase 7, product hardening:

- [ ] Task 10 adds context-aware bar rendering without fake live state.
- [ ] Task 11 enforces key/help/palette/CLI parity.
- [ ] Task 12 validates recovery, ASCII, no-color, small terminal, SSH, and
  nested mux paths.

Phase 8, release validation:

- [ ] Task 13 updates manual validation rows and instructions.
- [ ] `scripts/manual/validation_report.sh --self-test` passes.
- [ ] `scripts/manual/release_gate.sh --self-test` passes.
- [ ] Human-attached validation records are filled before any release-ready
  claim.

Phase 9, install and documentation closure:

- [ ] Task 14 verifies the one-command release install path and source/local
  install path.
- [ ] Task 14 installs the final built NoMux on this box.
- [ ] Task 14 updates README, plugin README, install docs, screenshot, and
  validation docs so public docs match final behavior.
- [ ] Task 14 verifies release packaging includes `nomux` and
  `nomux_app_shell.wasm`.
- [ ] Task 14 cleans stale test/probe workspaces or records why any remain.

### Subagent Work Packets

Use these packets if implementing with subagents:

| Packet | Task | Can Run In Parallel? | Review Focus |
| --- | --- | --- | --- |
| A | Task 1 | No, starts the visible-label baseline. | Label clarity, width behavior, README match. |
| B | Task 2 | After A. | Panel rendering, ASCII fallback, 80-column fit. |
| C | Task 3 | After B. | Bare `nomux` startup, nested/non-interactive/backend safety. |
| D | Task 3a | After C. | Chooser execution, no blocking in non-interactive mode. |
| E | Task 4 | After B; can start after C if labels are stable. | F1, Alt+Arrow, terminal fallback help. |
| F | Tasks 5-7 | After E. | Layout file generation, F9/Alt layout keys, CLI parity. |
| G | Tasks 8-8a | After E; independent of F except shared generated KDL review. | Mouse config, F12, copy/scrollback guidance. |
| H | Task 9 | After A. | Dangerous close labeling and confirmation behavior. |
| I | Tasks 10-12 | After C, E, F, G, H. | Context correctness, action parity, recovery/accessibility. |
| J | Task 13 | Last only. | Manual validation completeness and release gates. |
| K | Task 14 | After J. | One-command install, local installed binary, public docs, screenshot, release packaging. |

### Completion Checklist

Implementation is complete only when:

- [ ] Every task checkbox in this document is complete.
- [ ] Every phase definition of done is complete.
- [ ] `cargo fmt --check` passes.
- [ ] `cargo test` passes.
- [ ] Manual validation self-tests pass.
- [ ] Real attached Zellij validation covers startup, attach, chooser,
  splitting, layouts, focus, mouse, resize, copy/selection, help, leave, and
  reconnect.
- [ ] README describes the final installed behavior accurately.
- [ ] `plugins/nomux-app-shell/README.md` describes only validated plugin
  behavior, with unvalidated actions marked as hints/fallbacks.
- [ ] `install.sh --dry-run`, release packaging tests, and source/local install
  tests prove a one-command path.
- [ ] `nomux` is installed on this box from the final built version.
- [ ] `nomux doctor` from the installed binary passes or reports only known
  environment prerequisites.
- [ ] Existing stale probe sessions created during testing are cleaned up or
  intentionally documented.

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
- Mouse mode is important context, but it should be shown only when known from
  explicit config/layout/CLI context; NoMux should not guess live per-client
  mouse capture state.
- Mouse discoverability is not just a config toggle. Users need a clear way to
  tell whether a mouse problem is caused by terminal support, SSH/nested mux
  behavior, Zellij mouse mode, or NoMux config.

## Mission-Level Product Principles

These principles should guide every control, menu, label, and fallback:

1. **No dead ends.** Every screen should answer what the user can do next, how
   to leave safely, and how to get back.
2. **Plain-language intent first.** Prefer `Leave`, `New Pane`, `Split Right`,
   `Layouts`, and `Reconnect` in visible UI. Keep technical words such as
   `detach`, `backend session`, and `metadata` in detailed help.
3. **Three paths for important actions.** Core operations must be reachable by
   visible keybinding, menu/help/palette discovery, and explicit CLI command.
4. **Current context is always visible.** The user should see workspace name,
   pane count when known, mouse mode, and the safest escape/reconnect hint.
5. **Safe before powerful.** Destructive actions should look different, explain
   the consequence, and have a recovery path where possible.
6. **Terminal variability is normal.** F-keys, Alt keys, mouse capture, Unicode,
   color, SSH, and nested multiplexers vary. NoMux should detect, document, and
   offer fallbacks instead of assuming the best case.
7. **Visual, not noisy.** Use boxes, grouping, and whitespace for menus/help,
   but keep the persistent bar compact enough that it does not steal the user's
   workspace.
8. **Do not fake interactivity.** Static fallback text must not look clickable.
   Clickable menu claims belong only to the app-shell plugin after validation
   proves it receives keyboard and mouse events in an attached Zellij client.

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
- Provide a visible keybinding to temporarily toggle mouse mode during a session
  so users can recover normal terminal selection/copy without editing config.
- Show mouse mode in the action bar when NoMux has explicit context, such as a
  generated layout/config value or `nomux action bar --mouse on|off`.
- Prefer click-to-focus behavior when the backend/terminal supports it.
- Let users resize/select panes using Zellij's native mouse behavior when available.
- Document that pane borders can usually be dragged to resize when mouse mode is enabled, but this is backend/terminal-dependent.
- Document mouse wheel behavior honestly: wheel input may scroll terminal scrollback or the focused pane depending on terminal, shell program, and Zellij mode.
- Explain that holding Shift lets the terminal handle selection/copy when Zellij mouse mode captures mouse events.
- Pair every mouse gesture with a keyboard equivalent in help and validation:
  click-to-focus maps to `Alt+Arrow`/`F7`, border drag maps to keyboard resize
  actions, wheel/scrollback maps to terminal scrollback/copy-mode guidance, and
  selection/copy maps to Shift-selection or `mouse = "disabled"`.
- Provide a mouse troubleshooting path in `nomux help terminal` and `nomux
  doctor`: show the configured `ui.mouse` value, explain that live mouse
  capture cannot be detected yet, and point to `F12` plus durable config
  fallback.
- Treat mouse as a convenience layer, never as the only way to reach a core
  operation.

Not supported by the static fallback strip:

- Clickable NoMux action-bar text. The fallback bar is static terminal output in
  a pane; it does not receive mouse click events.
- A mouse-driven command palette in fallback mode. The packaged app-shell plugin
  is the clickable/menu path and must be validated separately before public
  docs claim mouse-driven behavior.
- Live detection of per-client mouse capture state. `F12` can toggle it, but
  NoMux should not claim the current runtime state until a future backend API or
  event receiver can report it.
- Right-click context menus, double-click actions, drag-and-drop pane movement,
  or clickable tab/pane labels in fallback mode. These would be misleading if
  described as supported by static terminal output.

References:

- Zellij supports configurable keybindings and actions such as `NewPane`, `MoveFocus`, `Run`, `Detach`, `ToggleMouseMode`, and `OverrideLayout`: https://zellij.dev/documentation/keybindings-possible-actions.html
- Zellij supports `mouse_mode` and notes mouse/copy tradeoffs: https://zellij.dev/documentation/options
- Zellij compatibility docs describe using Shift to let the terminal handle selection/copy when mouse mode is active: https://zellij.dev/documentation/compatibility.html
- Zellij documents `zellij action override-layout /path/to/layout.kdl --retain-existing-terminal-panes --apply-only-to-active-tab` for applying layouts to the active tab: https://zellij.dev/documentation/layouts.html

## Plan Review Corrections

This plan was reviewed against the current code and Zellij capabilities. These
constraints are now part of the implementation contract:

- `F9 Layouts` is a discoverability panel, not a truly interactive clickable or
  key-capturing menu. A static command pane cannot receive `1`, `2`, `4`, or
  mouse clicks as NoMux menu choices.
- Immediate layout application must use direct keybindings such as `Alt+1`,
  `Alt+2`, and `Alt+4`, plus CLI commands such as `nomux action layout 2x2`.
- `nomux action layout <shape>` must be implemented before help, palette, or
  validation can claim that CLI fallback exists.
- Mouse mode should be implemented through Zellij `mouse_mode` and documented
  terminal behavior. Static fallback labels remain non-clickable; app-shell
  plugin clickability must be validated before README/install text presents it
  as the normal UI.
- Mouse help must distinguish supported native behavior from unsupported NoMux
  UI behavior: click pane to focus, drag pane borders to resize when supported,
  wheel behavior varies by terminal/application, and NoMux labels are not
  clickable controls.
- Mouse state rendering must be opt-in/contextual: `--mouse on` and
  `--mouse off` are acceptable for previews and generated action panes;
  silently inferring live state from the presence of Zellij is not acceptable.
- Zellij supports `ToggleMouseMode` as a keybinding action, but the local
  Zellij 0.43.1 CLI does not expose `zellij action toggle-mouse-mode`.
  Therefore temporary mouse toggling is keybinding-only in this plan.
- Context-aware action bars may only show workspace name, pane count, and mouse
  mode when that data is known from metadata, config/layout generation, or
  explicit arguments. They must not pretend to be live pane telemetry.

## Target User Flow

### Starting Or Reconnecting

NoMux has two modes:

- **Command mode** remains explicit and scriptable: `nomux new`, `nomux
  attach`, `nomux sessions`, `nomux cleanup`, `nomux doctor`, and named
  templates such as `nomux start monitor --detach`.
- **Bare interactive `nomux`** is the friendly app entrypoint. It should do the
  sensible thing without making the user remember a second command.

Bare `nomux` flow:

1. **Already inside a NoMux/Zellij workspace:** do not start a nested
   workspace. Show a compact reminder: `You are already inside NoMux. Press F1
   for help or F10 to leave.`
2. **No running, exited, stale, or unmanaged sessions:** start a new workspace
   immediately using the same config/default-layout path as `nomux new`. Name
   it from the current directory via the existing default-name logic; if that
   name already exists, choose a numbered suffix rather than overwriting
   metadata.
3. **Exactly one running NoMux workspace:** attach to it immediately.
4. **Multiple running workspaces:** show the session chooser.
5. **Only exited/stale/unmanaged rows:** show the session chooser rather than
   auto-starting, so users can recover or clean up intentionally. "Recent" is
   not a fake state; it is sort/display metadata based on reliable
   `last_used_at`.
6. **Backend unavailable:** do not auto-start blindly. Show the backend warning
   and `nomux doctor` guidance.
7. **Non-interactive stdin/stdout:** never auto-start or attach. Print stable
   text/JSON session information and explicit commands so scripts are safe.

Multiple-session chooser:

```text
NoMux Sessions

[1] nomux     running   current project   4 panes   last used now
[2] os        running   /home/os          2 panes   12 min ago
[3] monitor   exited    can restore       2 panes   yesterday
[4] old-test  stale     cleanup needed    2 panes   3 days ago

Enter/1 Attach   2-4 Choose   N New   D Doctor   ? Help
```

The chooser should be line-oriented rather than a full-screen TUI in this
phase. It should work in ordinary terminals without raw mode: print rows, read
one line, then attach/start/doctor/help based on `Enter`, a number, or a short
letter command. This gives a real easy path without adding terminal-mode
complexity.

Chooser safety rules:

- `Enter` attaches/resurrects row 1 only when at least one row exists.
- `n` starts a new workspace using the same config/default-layout path as bare
  auto-start.
- `d` runs the same doctor report as `nomux doctor`.
- `?` prints concise help and exits without side effects.
- `q`, EOF, or an empty row set exits without side effects.
- Invalid input prints the valid choices and exits without side effects.
- Cleanup remains command-only unless a future task adds explicit confirmation;
  a single keypress must not delete metadata.

When NoMux cannot start interactively, the help/onboarding copy remains useful
as a fallback, not as the normal empty-state experience:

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

The bar should answer four questions without requiring help:

```text
Where am I?       NoMux dev
What is running?  3 panes
How do I learn?   F1 Help
How do I leave?   F10 Leave
```

If context cannot be known live, show only truthful static information and point
to `nomux sessions` or `F1 Help`; do not show stale pane counts.

Terminology:

- Use `Leave` in the bar for normal users.
- Keep `detach` in detailed docs and CLI help because it is the correct terminal-multiplexer term.
- Use `Close Pane` or `F6 Close Pane...` and mark it dangerous in help.

### Common Layouts

User should be able to create common shapes without thinking in multiplexer primitives:

```text
┌ NoMux Layouts ─────────────────────┐
│ Apply a layout                     │
│                                    │
│ Alt+1  Side by side  2 panes       │
│ Alt+2  Stacked       2 panes       │
│ Alt+4  Grid          4 panes       │
│                                    │
│ CLI: nomux action layout 2x2       │
│ Esc Cancel                         │
└────────────────────────────────────┘
```

Equivalent CLI:

```bash
nomux action layout 2x1
nomux action layout 1x2
nomux action layout 2x2
```

Future interactive menu:

- A true `F9` menu where `1`, `2`, `4`, or mouse clicks apply a layout requires
  a Zellij plugin, a persistent TUI pane with event handling, or an equivalent
  event receiver.
- Do not design static terminal text as if it were clickable or key-capturing.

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
Keyboard equivalent: Alt+Arrow or F7 Focus Next.
Drag pane borders to resize when supported.
Keyboard equivalent: nomux action resize increase|decrease left|right|up|down.
Mouse wheel behavior depends on terminal, Zellij mode, and the focused program.
F12 toggles mouse mode for this Zellij client when copy/selection gets in the way.
Hold Shift when selecting/copying terminal text.
Durable fallback: set mouse = "disabled" if this terminal makes copy/scrollback painful.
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
│ Drag borders to resize when supported.                  │
│ Mouse wheel behavior depends on terminal/app support.   │
│ F12 toggles mouse for this session.                     │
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

### Leaving And Returning

Leaving is a core flow, not an advanced action. The user model should be:

```text
F10 Leave
Your workspace keeps running.
Return later with: nomux
```

If Zellij cannot show a post-detach message from the keybinding, NoMux should
communicate this before detach in the help panel, onboarding, README, and attach
flow.

### Recovery From Mistakes

Closing a pane may terminate work. NoMux cannot undo every terminal command, but
it can reduce damage:

- make close visually dangerous,
- prefer confirmation where NoMux controls the action,
- keep recent saved-command and pane-preset history visible,
- provide `nomux command history` and future `nomux pane reopen-last` behavior
  for commands NoMux launched itself.

### Accessibility And Rendering

The visual language must work without color, Unicode, or a wide terminal:

- Never rely on color alone.
- Every arrow/icon must have an ASCII word fallback.
- Boxed panels must fit in 80 columns and have ASCII variants.
- Small terminals should degrade to `F1 Help | F10 Leave`.
- `NO_COLOR=1`, `TERM=dumb`, `unicode = "ascii"`, and `mouse = "disabled"`
  should remain first-class validation paths.

## File Structure

- Modify `src/control/render.rs`: render clearer labels, contextual workspace/pane summary, and width-aware variants.
- Create `src/control/panels.rs`: render boxed help and layout panels with Unicode and ASCII modes.
- Modify `src/control/actions.rs`: add clearer action labels where needed.
- Modify `src/control/executor.rs`: execute pane actions or return precise unsupported messages.
- Modify `src/backend/zellij.rs`: add `zellij action override-layout` calls for layout application.
- Modify `src/layouts.rs`: generate richer NoMux Zellij config, mouse options, directional focus keys, F1 help, F9 layout menu support, and quick layout files.
- Modify `src/cli.rs`: pass loaded config into Zellij config materialization, add `nomux action layout`, improve help topics.
- Modify `src/config.rs`: no schema expansion is planned; use the existing `mouse` and `unicode` settings.
- Modify `README.md`: update controls, layout, and mouse sections.
- Modify `plugins/nomux-app-shell/README.md`: keep plugin behavior and
  validation claims aligned with the packaged app shell.
- Modify `install.sh`: verify one-command release install and add local
  checkout/source install support when needed.
- Modify `.github/workflows/release.yml`: keep release archives aligned with
  README install claims.
- Modify `docs/assets/nomux-screenshot.svg`: keep the GitHub landing-page
  screenshot faithful to final visible behavior.
- Modify `docs/dogfood-matrix.md` and `docs/validation-log.md`: record final
  validation/install evidence.
- Modify `tests/control_executor.rs`: unit-test bar rendering and action behavior.
- Create `tests/control_panels.rs`: unit-test boxed panel rendering, ASCII fallback, and width constraints.
- Modify `tests/layout_resolution.rs`: test generated KDL for new keys, mouse settings, and layout files.
- Modify `tests/cli_smoke.rs`: test help output, action bar output, and new action CLI.
- Modify `tests/config_state.rs`: only update if config parsing expectations change; otherwise leave it untouched.
- Modify `tests/manual_validation_scripts.rs`: test install/release/documentation
  guardrails.

## Cross-Cutting Implementation Rules

These rules apply to every task:

- **One source of truth for labels.** Prefer deriving visible labels from
  `essential_actions()` and the panel renderers instead of hand-copying strings
  in unrelated places. If a label changes, update bar, help, palette, README,
  and validation text in the same task.
- **Every visible action must have parity.** A visible keybinding must have a
  help row, a CLI fallback, and a palette/search row unless the plan explicitly
  marks it as keybinding-only, such as `F10 Leave` or `F12 Toggle Mouse`.
- **No fake live state.** Do not show pane count, mouse state, workspace name,
  or recovery state unless it comes from metadata, config, explicit CLI input,
  or a documented backend query.
- **No fake clickability.** Static terminal text must never look or read as a
  clickable UI control.
- **Keep generated KDL version-conscious.** If Zellij rejects KDL syntax, keep
  the product behavior and adjust the generated KDL to the installed Zellij
  version rather than weakening the user-facing control model.
- **Do not hide escape routes.** Every panel/help/onboarding surface must show
  either `F10 Leave`, `Esc Cancel`, or an explicit command fallback.

## Review Checklists

Run this checklist after each phase:

- [ ] `cargo fmt --check`
- [ ] The phase's focused tests pass.
- [ ] Existing tests that mention F-keys, action bar, layouts, mouse, palette,
  help, or terminal fallbacks are updated and pass.
- [ ] README examples match actual rendered labels.
- [ ] `nomux help actions` names every visible key and its fallback.
- [ ] `nomux palette --query <action>` can discover every non-destructive
  visible action except `F10 Leave`.
- [ ] Small-width output still includes help and leave.
- [ ] ASCII/no-color output remains understandable.

Run this checklist before a release-ready claim:

- [ ] `cargo test`
- [ ] `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml`
- [ ] `scripts/manual/preflight_validation.sh`
- [ ] `scripts/manual/validation_report.sh --self-test`
- [ ] `scripts/manual/release_gate.sh --self-test`
- [ ] `./install.sh --dry-run`
- [ ] `./install.sh --from-source --source-dir . --dry-run`
- [ ] Final `./install.sh --from-source --source-dir .` has installed NoMux on
  this box.
- [ ] Human-attached validation rows are filled for local terminal, SSH, nested
  mux, F-keys, Alt+Arrow, app-shell plugin menu, mouse, copy/scrollback, ASCII,
  no-color, small terminal, CLI fallback parity, install behavior, and recovery
  guidance.

## Known Deferrals

These are intentionally out of scope for the static fallback strip:

- Clickable fallback status-bar buttons.
- Mouse-driven fallback command palette.
- True interactive fallback `F9` menu that captures `1`, `2`, `4`, or clicks.
- Undo for arbitrary terminal commands.
- `nomux pane reopen-last`; this plan only improves recovery guidance through
  existing saved-command history.

## Risk Register

| Risk | Impact | Mitigation |
| --- | --- | --- |
| Zellij KDL syntax differs from the planned examples. | F1/F9/Alt layout bindings fail at runtime. | Validate generated config with real Zellij 0.43.1 during Phase 3/4; adjust KDL syntax while keeping the same user-facing controls. |
| Function keys or Alt+Arrow do not reach Zellij in SSH or nested mux environments. | Users cannot use the visible shortcuts. | Keep CLI fallbacks in help/palette and validate SSH/nested mux rows before release-ready claims. |
| Mouse mode interferes with terminal text selection. | Users lose copy/scrollback ergonomics. | Document Shift-selection, support `mouse = "disabled"`, and validate both enabled and disabled modes. |
| Mouse wheel or border-drag behavior differs by terminal/application. | Users may expect GUI-like consistency that terminals cannot guarantee. | Describe these as backend-dependent affordances, keep keyboard equivalents visible, and validate focus, resize, wheel, Shift-copy, and disabled modes separately. |
| F12 is intercepted by the terminal, OS, SSH client, or nested mux. | Users cannot toggle mouse mode temporarily. | Keep `mouse = "disabled"` as the durable fallback and document Shift-selection; validate F12 separately from general mouse support. |
| Action labels drift between bar, help, palette, panels, and README. | Discoverability becomes inconsistent. | Use the review checklist after each phase; update tests that assert exact visible labels. |
| Pane count shown in the bar becomes stale. | Users mistrust the UI. | Only show pane count from explicit input or metadata; omit it when unknown. |
| Close-pane remains immediately destructive through direct Zellij keybinding. | Users may terminate work accidentally. | Mark it visually as dangerous now; track plugin/TUI confirmation as a future project. |
| Quick layout override disrupts existing panes unexpectedly. | Applying layouts feels unsafe. | Use `retain_existing_terminal_panes true` and `apply_only_to_active_tab true`; validate with real panes before release-ready claims. |
| Bare `nomux` auto-start creates duplicate or nested workspaces. | The easy default becomes surprising and messy. | Guard `ZELLIJ`/nested contexts, route stale/recovery rows to the chooser, and use numbered suffixes only for true normal-name collisions. |

## Definition Of Done By Phase

Phase 1 is complete when:

- [ ] The persistent action bar no longer contains unexplained abbreviations.
- [ ] Wide, compact, and narrow bars remain within the requested width.
- [ ] README examples use the same labels as the rendered bar.

Phase 2 is complete when:

- [ ] Help and layout panels have Unicode and ASCII renderers.
- [ ] Boxed panels fit in 80 columns.
- [ ] Bare interactive `nomux` inside an existing Zellij client does not start
  a nested workspace.
- [ ] Bare interactive `nomux` starts a new workspace when no sessions exist.
- [ ] Bare interactive `nomux` does not auto-start when the Zellij backend is
  unavailable; it shows the backend warning and doctor guidance instead.
- [ ] Bare non-interactive `nomux` keeps stable onboarding/session output and
  does not auto-start a workspace.
- [ ] The session chooser handles multiple running, exited, stale, unmanaged,
  and project-matching rows with explicit next actions.
- [ ] Interactive session chooser accepts `Enter`, row numbers, `n`, `d`, `?`,
  and `q` without requiring raw terminal mode.
- [ ] Invalid chooser input, EOF, and empty row sets exit without side effects.
- [ ] PTY smoke checks prove interactive bare `nomux` starts or attaches when
  the backend is available, and refuses to auto-start when the backend is
  unavailable.

Phase 3 is complete when:

- [ ] `F1` opens readable help.
- [ ] Alt+Arrow focus bindings exist.
- [ ] `nomux help terminal` documents fallback commands for broken keys.

Phase 4 is complete when:

- [ ] Quick layout files are materialized.
- [ ] `F9` opens an honest layout help panel.
- [ ] `Alt+1`, `Alt+2`, and `Alt+4` apply quick layouts with Zellij `OverrideLayout`.
- [ ] `nomux action layout 2x1|1x2|2x2` applies the same layouts.

Phase 5 is complete when:

- [ ] `ui.mouse = "auto" | "enabled" | "disabled"` changes generated Zellij `mouse_mode`.
- [ ] `F12` toggles Zellij mouse mode at runtime with `ToggleMouseMode`.
- [ ] Help explains click-to-focus as backend/terminal-dependent.
- [ ] Help explains border-drag resize as backend/terminal-dependent.
- [ ] Help explains mouse wheel behavior as terminal/application-dependent.
- [ ] Help explains that `F12` is keybinding-only because Zellij 0.43.1 does
  not expose a CLI mouse-toggle action.
- [ ] Help explains Shift-selection for terminal copy.
- [ ] Help and doctor show the configured mouse mode and explain that live
  mouse capture state cannot yet be detected.
- [ ] Help pairs each mouse gesture with a keyboard/CLI fallback.

Phase 6 is complete when:

- [ ] Close-pane labels communicate danger.
- [ ] CLI-controlled close still requires `--yes`.
- [ ] Help explains that close may terminate the command in the pane.

Phase 7 is complete when:

- [ ] The bar can show workspace name only when known.
- [ ] The bar can show pane count only when known.
- [ ] Each visible key has a documented CLI fallback.
- [ ] Terminal help covers no-color, ASCII, mouse-disabled, and recovery paths.

Phase 8 is complete when:

- [ ] Manual validation rows cover local terminal, SSH, nested mux, F-keys,
  Alt+Arrow, mouse, copy/scrollback, ASCII, no-color, small terminal, CLI
  fallback parity, and recovery guidance.
- [ ] `scripts/manual/validation_report.sh --self-test` passes.
- [ ] `scripts/manual/release_gate.sh --self-test` passes.

Phase 9 is complete when:

- [ ] `install.sh --dry-run` shows the one-command release install path.
- [ ] Local source install works from this checkout without requiring a GitHub
  release.
- [ ] Release packaging contains `nomux`, `nomux_app_shell.wasm`, and `README.md`
  for every supported target.
- [ ] The installed `nomux` on this box is the final built version.
- [ ] README, plugin README, install docs, screenshot, dogfood matrix, and
  validation log match the final installed behavior.
- [ ] Stale probe sessions/metadata from implementation are cleaned up or
  documented.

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

## Phase 2: Add Visual Panels And The Friendly Default Entrypoint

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
    assert!(panel.contains("Drag borders to resize"));
    assert!(panel.contains("Mouse wheel behavior depends"));
    assert!(panel.contains("└"));
}

#[test]
fn layout_panel_uses_boxed_unicode_layout() {
    let panel = render_layout_panel(PanelGlyphMode::Unicode);

    assert!(panel.contains("┌ NoMux Layouts"));
    assert!(panel.contains("Apply a layout"));
    assert!(panel.contains("Alt+1  Side by side"));
    assert!(panel.contains("Alt+2  Stacked"));
    assert!(panel.contains("Alt+4  Grid"));
    assert!(panel.contains("nomux action layout 2x2"));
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
            "│ Drag borders to resize when supported.                  │",
            "│ Mouse wheel behavior depends on terminal/app support.   │",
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
            "| Drag borders to resize when supported.                 |",
            "| Mouse wheel behavior depends on terminal/app support.  |",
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
            "│ Apply a layout                     │",
            "│                                    │",
            "│ Alt+1  Side by side  2 panes       │",
            "│ Alt+2  Stacked       2 panes       │",
            "│ Alt+4  Grid          4 panes       │",
            "│                                    │",
            "│ CLI: nomux action layout 2x2       │",
            "│ Esc Cancel                         │",
            "└────────────────────────────────────┘",
        ]
        .join("\n"),
        PanelGlyphMode::Ascii => [
            "+ NoMux Layouts --------------------+",
            "| Apply a layout                    |",
            "|                                   |",
            "| Alt+1  Side by side  2 panes      |",
            "| Alt+2  Stacked       2 panes      |",
            "| Alt+4  Grid          4 panes      |",
            "|                                   |",
            "| CLI: nomux action layout 2x2      |",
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

### Task 3: Make Bare `nomux` The Friendly Entrypoint

**Files:**
- Modify: `src/cli.rs`
- Modify: `src/commands/workspace.rs`
- Test: `tests/cli_smoke.rs`
- Test: `tests/workspace_commands.rs`
- Docs: `README.md`

- [ ] **Step 1: Write failing default-action tests**

Update `tests/workspace_commands.rs` with focused tests for the product
decision:

```rust
#[test]
fn default_action_starts_new_workspace_when_no_sessions_exist() {
    let temp_dir = tempfile::tempdir().unwrap();
    let manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());

    assert_eq!(
        manager.default_action().unwrap(),
        DefaultAction::StartNew
    );
}

#[test]
fn default_action_uses_lobby_for_recovery_only_rows() {
    let temp_dir = tempfile::tempdir().unwrap();
    let setup_manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());
    let stale = setup_manager
        .create_workspace("old".to_string(), "simple".to_string(), true)
        .unwrap();
    assert_eq!(stale.display_name, "old");

    let manager = WorkspaceManager::new(MockBackend::default(), temp_dir.path());

    match manager.default_action().unwrap() {
        DefaultAction::Lobby(rows) => {
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].display_name, "old");
            assert_eq!(rows[0].state, ReconciledState::StaleMetadata);
        }
        other => panic!("expected lobby for stale row, got {other:?}"),
    }
}
```

Run:

```bash
cargo test --test workspace_commands default_action_starts_new_workspace_when_no_sessions_exist
cargo test --test workspace_commands default_action_uses_lobby_for_recovery_only_rows
```

Expected: the first test fails because the current empty action is
`DefaultAction::Empty`.

- [ ] **Step 2: Add the new default action**

Modify `src/commands/workspace.rs`:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefaultAction {
    StartNew,
    Attach(String),
    Lobby(Vec<WorkspaceSummary>),
}
```

Then update `default_action_for`:

```rust
match normal.as_slice() {
    [] if sessions.is_empty() => DefaultAction::StartNew,
    [] => DefaultAction::Lobby(sessions),
    [summary] => DefaultAction::Attach(summary.display_name.clone()),
    _ => DefaultAction::Lobby(sessions),
}
```

Keep the existing earlier guard that sends mixed normal/recovery rows to the
lobby.

- [ ] **Step 3: Add a testable runtime-mode seam**

Modify `src/cli.rs` so production still uses real terminal detection, but tests
can cover behavior without opening a PTY. Also pass the loaded paths/config into
the default path so auto-start uses the same default layout and app-shell
resolution as `nomux new`:

First update `src/cli.rs::default_action_for_sessions` to match the new
workspace-level behavior:

```rust
fn default_action_for_sessions(sessions: Vec<WorkspaceSummary>) -> DefaultAction {
    let normal: Vec<_> = sessions
        .iter()
        .filter(|summary| summary.state == ReconciledState::Normal)
        .cloned()
        .collect();

    if normal.len() != sessions.len() && !sessions.is_empty() {
        return DefaultAction::Lobby(sessions);
    }

    match normal.as_slice() {
        [] if sessions.is_empty() => DefaultAction::StartNew,
        [] => DefaultAction::Lobby(sessions),
        [summary] => DefaultAction::Attach(summary.display_name.clone()),
        _ => DefaultAction::Lobby(sessions),
    }
}
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DefaultRuntimeMode {
    Interactive,
    NonInteractive,
}

fn default_runtime_mode() -> DefaultRuntimeMode {
    if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
        DefaultRuntimeMode::Interactive
    } else {
        DefaultRuntimeMode::NonInteractive
    }
}
```

Then split the current default path:

```rust
fn run_default(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
) -> Result<()> {
    if std::env::var_os("ZELLIJ").is_some() {
        println!("You are already inside NoMux/Zellij.");
        println!("Press F1 for help or F10 to leave a NoMux workspace.");
        return Ok(());
    }
    run_default_with_mode(paths, config, manager, default_runtime_mode())
}

fn run_default_with_mode(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    mode: DefaultRuntimeMode,
) -> Result<()> {
    let report = manager.session_report()?;
    let backend_unavailable = report.backend_warning.is_some();
    print_backend_warning(report.backend_warning.as_deref());
    match default_action_for_sessions(report.sessions) {
        DefaultAction::StartNew if backend_unavailable => {
            print_start_screen();
            print_first_run_tip();
        }
        DefaultAction::StartNew => match mode {
            DefaultRuntimeMode::Interactive => {
                let metadata =
                    create_default_workspace(paths, config, manager, default_workspace_name())?;
                println!("Started workspace {}", metadata.display_name);
            }
            DefaultRuntimeMode::NonInteractive => {
                print_start_screen();
                print_first_run_tip();
            }
        },
        DefaultAction::Attach(name) => match mode {
            DefaultRuntimeMode::Interactive => {
                let metadata = manager.attach_workspace(Some(&name))?;
                println!("Attached workspace {}", metadata.display_name);
            }
            DefaultRuntimeMode::NonInteractive => {
                let sessions = manager.sessions()?;
                print_sessions(&sessions);
                println!("Attach with: nomux attach {}", quote_command_arg(&name));
            }
        },
        DefaultAction::Lobby(sessions) => {
            print_lobby(&sessions);
        }
    }
    Ok(())
}
```

Add a helper that extracts the existing `Command::New` default-layout
resolution instead of duplicating or hardcoding layout names:

```rust
fn create_default_workspace(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    name: String,
) -> Result<WorkspaceMetadata> {
    let layout = config.workspace.default_layout.clone();
    let layout = resolve_layout_reference_with_context(
        paths,
        &layout,
        Some(BuiltinLayoutContext {
            workspace_name: name.clone(),
            mouse: config.ui.mouse.clone(),
        }),
        action_surface_for_config(paths, config)?,
    )?;
    print_first_run_tip();
    manager.create_workspace_with_action_bar(
        name,
        layout,
        false,
        config.ui.show_action_bar,
    )
}
```

Then update `match command { None => ... }`:

```rust
None => run_default(
    &paths,
    config
        .as_ref()
        .expect("config is loaded for workspace commands"),
    &manager,
),
```

If `create_default_workspace` rejects the default name because stale metadata
exists, the final implementation must not overwrite it. The preferred behavior
is already covered by `DefaultAction::Lobby` when recovery rows exist. Use a
numbered suffix helper only for true normal-name collisions.

- [ ] **Step 4: Write CLI tests for non-interactive safety**

Add a nested-context regression test:

```rust
#[test]
fn default_inside_zellij_does_not_start_nested_workspace() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "1")
        .assert()
        .success()
        .stdout(contains("already inside NoMux/Zellij"))
        .stdout(contains("F1"))
        .stdout(contains("F10"));

    let sessions = std::fs::read_dir(home.path().join("workspaces"));
    assert!(sessions.is_err(), "nested nomux must not create metadata");
}
```

Keep this no-session non-interactive behavior:

```rust
#[test]
fn default_non_interactive_empty_state_shows_onboarding_without_starting() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some(""));

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env_remove("ZELLIJ")
        .env_remove("ZELLIJ_SESSION_NAME")
        .assert()
        .success()
        .stdout(contains("NoMux keeps terminal workspaces running"))
        .stdout(contains("Start:"))
        .stdout(contains("nomux new dev"))
        .stdout(contains("Later:"));

    let sessions = std::fs::read_dir(home.path().join("workspaces"));
    assert!(sessions.is_err(), "non-interactive nomux must not create metadata");
}
```

Run:

```bash
cargo test --test cli_smoke default_non_interactive_empty_state_shows_onboarding_without_starting
```

Expected: pass once `DefaultAction::StartNew` is guarded by
`DefaultRuntimeMode::NonInteractive`.

Add a backend-unavailable regression test next to the fake-Zellij helpers in
`tests/cli_smoke.rs`. The helper should write a fake `zellij` executable whose
`list-sessions` command exits non-zero:

```rust
#[test]
fn default_backend_unavailable_does_not_autostart_workspace() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_list_error("zellij unavailable");

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env_remove("ZELLIJ")
        .env_remove("ZELLIJ_SESSION_NAME")
        .assert()
        .success()
        .stderr(contains("Backend warning"))
        .stderr(contains("nomux doctor"))
        .stdout(contains("NoMux keeps terminal workspaces running"));

    let sessions = std::fs::read_dir(home.path().join("workspaces"));
    assert!(
        sessions.is_err(),
        "backend failure must not create workspace metadata"
    );
}
```

Add this helper beside `fake_zellij_dir_with_log`:

```rust
fn fake_zellij_dir_with_list_error(message: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("zellij");
    std::fs::write(
        &script,
        format!(
            r#"#!/bin/sh
if [ "$1" = "--config" ]; then
  shift 2
fi
if [ "$1" = "list-sessions" ]; then
  echo "{message}" >&2
  exit 1
fi
exit 0
"#
        ),
    )
    .unwrap();
    make_executable(&script);
    dir
}
```

- [ ] **Step 5: Write CLI test for existing single-session attach fallback**

Keep non-interactive single-session output command-oriented:

```bash
cargo test --test cli_smoke default_command_quotes_single_workspace_attach_command
```

Expected: pass and continue to print `Attach with: nomux attach <name>` rather
than attaching when stdin/stdout are not terminals.

- [ ] **Step 6: Update README and plan-facing copy**

Update README so the user-facing first command is:

```text
nomux
```

Then describe command mode directly below:

```text
Use explicit commands when you want exact control:
  nomux new [name]
  nomux attach [name]
  nomux sessions
  nomux doctor
```

Do not make the README imply users must learn `nomux new dev` before trying
NoMux.

- [ ] **Step 7: Run focused tests**

```bash
cargo test --test workspace_commands default_action_starts_new_workspace_when_no_sessions_exist
cargo test --test workspace_commands default_action_uses_lobby_for_recovery_only_rows
cargo test --test cli_smoke default_inside_zellij_does_not_start_nested_workspace
cargo test --test cli_smoke default_non_interactive_empty_state_shows_onboarding_without_starting
cargo test --test cli_smoke default_backend_unavailable_does_not_autostart_workspace
cargo test --test cli_smoke default_command_quotes_single_workspace_attach_command
```

Expected: pass.

- [ ] **Step 8: Commit**

```bash
git add src/cli.rs src/commands/workspace.rs tests/cli_smoke.rs tests/workspace_commands.rs README.md
git commit -m "feat: make bare nomux start or reconnect"
```

### Task 3a: Add A Real Line-Oriented Session Chooser

**Files:**
- Modify: `src/cli.rs`
- Modify: `src/control/session_picker.rs`
- Test: `tests/session_picker.rs`
- Test: `tests/cli_smoke.rs`

- [ ] **Step 1: Write parser tests for chooser input**

Add to `tests/session_picker.rs`:

```rust
#[test]
fn chooser_input_parses_default_numbers_and_commands() {
    assert_eq!(parse_lobby_choice("", 4).unwrap(), LobbyChoice::Row(0));
    assert_eq!(parse_lobby_choice("1", 4).unwrap(), LobbyChoice::Row(0));
    assert_eq!(parse_lobby_choice("4", 4).unwrap(), LobbyChoice::Row(3));
    assert_eq!(parse_lobby_choice("n", 4).unwrap(), LobbyChoice::New);
    assert_eq!(parse_lobby_choice("D", 4).unwrap(), LobbyChoice::Doctor);
    assert_eq!(parse_lobby_choice("?", 4).unwrap(), LobbyChoice::Help);
    assert_eq!(parse_lobby_choice("q", 4).unwrap(), LobbyChoice::Quit);
}

#[test]
fn chooser_input_rejects_out_of_range_rows() {
    let error = parse_lobby_choice("5", 4).unwrap_err().to_string();
    assert!(error.contains("choose 1-4"));
}

#[test]
fn chooser_input_rejects_empty_default_without_rows() {
    let error = parse_lobby_choice("", 0).unwrap_err().to_string();
    assert!(error.contains("no sessions"));
}
```

Run:

```bash
cargo test --test session_picker chooser_input_parses_default_numbers_and_commands
cargo test --test session_picker chooser_input_rejects_out_of_range_rows
```

Expected: fail because `LobbyChoice` and `parse_lobby_choice` do not exist.

- [ ] **Step 2: Implement the parser**

Add to `src/control/session_picker.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LobbyChoice {
    Row(usize),
    New,
    Doctor,
    Help,
    Quit,
}

pub fn parse_lobby_choice(input: &str, row_count: usize) -> anyhow::Result<LobbyChoice> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        if row_count == 0 {
            anyhow::bail!("no sessions to choose");
        }
        return Ok(LobbyChoice::Row(0));
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "n" => Ok(LobbyChoice::New),
        "d" => Ok(LobbyChoice::Doctor),
        "?" | "h" | "help" => Ok(LobbyChoice::Help),
        "q" | "quit" | "esc" => Ok(LobbyChoice::Quit),
        value => {
            let number: usize = value
                .parse()
                .map_err(|_| anyhow::anyhow!("unknown choice '{trimmed}'"))?;
            if number == 0 || number > row_count {
                anyhow::bail!("choose 1-{row_count}, Enter, n, d, ?, or q");
            }
            Ok(LobbyChoice::Row(number - 1))
        }
    }
}
```

Update the `src/cli.rs` session-picker import to include the parser and choice
type:

```rust
session_picker::{
    parse_lobby_choice, LobbyChoice, SessionPickerAction, SessionPickerFooterMode,
    SessionPickerRow, SessionPickerTable,
},
```

- [ ] **Step 3: Render numbered rows and prompt only for interactive output**

Replace the `DefaultAction::Lobby` arm in `run_default_with_mode` so
interactive lobbies execute a choice instead of only printing commands:

```rust
DefaultAction::Lobby(sessions) => {
    run_lobby(paths, config, manager, &sessions, mode)?;
}
```

Add `run_lobby` in `src/cli.rs`:

```rust
fn run_lobby(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    sessions: &[WorkspaceSummary],
    mode: DefaultRuntimeMode,
) -> Result<()> {
    if sessions.is_empty() {
        print_start_screen();
        return Ok(());
    }

    let current_project = current_project_path_for_lobby();
    let table = SessionPickerTable::from_summaries_for_project(
        sessions.to_vec(),
        current_project.as_deref(),
    );

    match mode {
        DefaultRuntimeMode::NonInteractive => {
            print_lobby_commands(&table, sessions);
            Ok(())
        }
        DefaultRuntimeMode::Interactive => {
            print_lobby_interactive(&table);
            print!("Enter choice: ");
            std::io::stdout().flush()?;

            let mut input = String::new();
            if std::io::stdin().read_line(&mut input)? == 0 {
                return Ok(());
            }
            match parse_lobby_choice(&input, table.rows.len()) {
                Ok(choice) => run_lobby_choice(paths, config, manager, &table.rows, choice),
                Err(err) => {
                    eprintln!("{err}");
                    eprintln!("Valid choices: Enter, 1-{}, n, d, ?, q", table.rows.len());
                    Ok(())
                }
            }
        }
    }
}
```

Split the existing print-only behavior into small helpers:

```rust
fn print_lobby_interactive(table: &SessionPickerTable) {
    println!("NoMux Sessions");
    for (index, row) in table.rows.iter().enumerate() {
        print_lobby_session_numbered(index + 1, row);
    }
    println!("Enter/1 Attach   N New   D Doctor   ? Help   Q Quit");
}

fn print_lobby_commands(table: &SessionPickerTable, sessions: &[WorkspaceSummary]) {
    println!("NoMux Sessions");
    println!("Run one of the shown commands to continue.");
    for row in &table.rows {
        print_lobby_session(row);
    }
    for line in SessionPickerTable::footer(SessionPickerFooterMode::Commands).lines {
        println!("{line}");
    }
    print_session_guidance(sessions);
}
```

Add a numbered-row printer that preserves the current row text but prefixes the
stable chooser number:

```rust
fn print_lobby_session_numbered(index: usize, row: &SessionPickerRow) {
    print!("[{index}] ");
    print_lobby_session(row);
}
```

Interactive output must show numbered rows and this prompt:

```text
Enter choice:
```

Non-interactive output must keep command lines and must not block reading stdin.
If reading the interactive line returns EOF, treat it as `LobbyChoice::Quit`.

- [ ] **Step 4: Dispatch row choices through existing primary actions**

In `src/cli.rs`, add a helper that maps the selected row to the row's existing
primary action:

```rust
fn run_lobby_choice(
    paths: &NomuxPaths,
    config: &Config,
    manager: &WorkspaceManager<ZellijBackend>,
    rows: &[SessionPickerRow],
    choice: LobbyChoice,
) -> Result<()> {
    match choice {
        LobbyChoice::Row(index) => match &rows[index].primary_action {
            SessionPickerAction::Attach { .. } | SessionPickerAction::Resurrect { .. } => {
                let metadata = manager.attach_workspace(Some(&rows[index].name))?;
                println!("Attached workspace {}", metadata.display_name);
            }
            SessionPickerAction::Cleanup { .. } => {
                println!(
                    "Cleanup requires confirmation: nomux cleanup {} --yes",
                    quote_command_arg(&rows[index].name)
                );
            }
            SessionPickerAction::InspectBackend { command } => println!("Run: {command}"),
        },
        LobbyChoice::New => {
            let metadata =
                create_default_workspace(paths, config, manager, default_workspace_name())?;
            println!("Started workspace {}", metadata.display_name);
        }
        LobbyChoice::Doctor => {
            let report = nomux::commands::doctor::build_report();
            nomux::commands::doctor::print_report(&report);
        }
        LobbyChoice::Help => {
            print_start_screen();
        }
        LobbyChoice::Quit => {}
    }
    Ok(())
}
```

Keep cleanup destructive actions command-only in this phase; do not delete
metadata from a single unconfirmed keypress.

If `LobbyChoice::New` fails because the default name already exists, print the
exact explicit command the user can run with a custom name:

```rust
println!("Workspace name is already in use. Start with: nomux new <name>");
```

- [ ] **Step 5: Add non-interactive regression test**

Add a `tests/cli_smoke.rs` test that creates two workspaces, runs bare `nomux`
through `assert_cmd`, and asserts output includes commands but the process does
not wait for input:

```rust
.stdout(contains("NoMux Sessions"))
.stdout(contains("Attach: nomux attach"))
.stdout(contains("New: nomux new"))
```

- [ ] **Step 6: Add PTY smoke coverage for interactive default behavior**

Add a manual script or focused test helper that runs bare `nomux` under a PTY
with fake Zellij on `PATH`. Use the existing fake-Zellij pattern from
`tests/cli_smoke.rs` and the system `script` command when available:

```bash
script -qfec 'env -u ZELLIJ -u ZELLIJ_SESSION_NAME NOMUX_HOME="$tmp_home" PATH="$fake_zellij_dir:$PATH" nomux' /dev/null
```

Expected evidence:

- the output contains `Started workspace`,
- fake Zellij log contains an attach/create command,
- one workspace metadata file exists under `$NOMUX_HOME/workspaces`,
- the output does not contain the passive onboarding-only `Start:` block.

Add the matching backend-failure PTY smoke with a fake `zellij` that exits
non-zero for `list-sessions` after shifting any leading `--config <path>` args:

```bash
tmp_home="$(mktemp -d)"
fake_zellij_dir="$(mktemp -d)"
cat > "$fake_zellij_dir/zellij" <<'SH'
#!/bin/sh
if [ "$1" = "--config" ]; then
  shift 2
fi
if [ "$1" = "list-sessions" ]; then
  echo "zellij unavailable" >&2
  exit 1
fi
exit 0
SH
chmod +x "$fake_zellij_dir/zellij"
script -qfec 'env -u ZELLIJ -u ZELLIJ_SESSION_NAME NOMUX_HOME="'"$tmp_home"'" PATH="'"$fake_zellij_dir"':$PATH" nomux' /dev/null
test ! -d "$tmp_home/workspaces"
```

Expected evidence:

- the output contains `Backend warning`,
- the output contains `nomux doctor`,
- the output does not contain `Started workspace`,
- no workspace metadata directory is created.

If `script` is unavailable on a target platform, record that as an N/A manual
validation cell and keep the Linux CI smoke active.

- [ ] **Step 7: Run focused tests**

```bash
cargo test --test session_picker chooser_input_parses_default_numbers_and_commands
cargo test --test session_picker chooser_input_rejects_out_of_range_rows
cargo test --test session_picker chooser_input_rejects_empty_default_without_rows
cargo test --test cli_smoke default_lobby_shows_attach_commands_for_multiple_running_workspaces
```

Expected: pass.

- [ ] **Step 8: Commit**

```bash
git add src/cli.rs src/control/session_picker.rs tests/session_picker.rs tests/cli_smoke.rs
git commit -m "feat: add line-oriented session chooser"
```

---

## Phase 3: Add Help And Directional Focus Keys

### Task 4: Add F1 Help And Alt+Arrow Focus Bindings

**Files:**
- Modify: `src/layouts.rs`
- Modify: `src/cli.rs`
- Modify: `src/commands/doctor.rs`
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

In `src/cli.rs::run_action`, make `ActionCommand::Help` render the boxed help
panel from `src/control/panels.rs`:

```rust
if matches!(command, ActionCommand::Help) {
    let glyphs = if config.ui.unicode == UnicodeMode::Ascii {
        PanelGlyphMode::Ascii
    } else {
        PanelGlyphMode::Unicode
    };
    println!("{}", render_help_panel(glyphs));
    return Ok(());
}
```

In `src/cli.rs::print_help_topic`, update the `actions` topic copy:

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
cargo test --test cli_smoke action_help_prints_discoverable_operations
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
println!("  Drag pane borders to resize when supported.");
println!("  Mouse wheel behavior depends on terminal, Zellij mode, and focused program.");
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
assert!(config.contains("bind \"Alt 1\""));
assert!(config.contains("bind \"Alt 2\""));
assert!(config.contains("bind \"Alt 4\""));
assert!(config.contains("OverrideLayout"));
assert!(config.contains("retain_existing_terminal_panes true"));
assert!(config.contains("apply_only_to_active_tab true"));
```

Run:

```bash
cargo test --test layout_resolution zellij_config_materializes_nomux_function_key_bindings
```

Expected: fails because F9 is not generated.

- [ ] **Step 2: Change config generation from constant to function**

Replace `NOMUX_ZELLIJ_CONFIG` with a function:

```rust
pub fn render_zellij_config(quick: &QuickLayoutPaths) -> String {
    format!(
        r#"keybinds {{
    shared_except "locked" {{
        bind "F9" {{
            Run "sh" "-lc" "printf 'NoMux Layouts\nAlt+1 side-by-side\nAlt+2 stacked\nAlt+4 grid\nCLI: nomux action layout 2x2\n'; sleep 3600" {{
                floating true
                width "70%"
                height "50%"
                name "NoMux Layouts"
            }}
        }}
        bind "Alt 1" {{
            OverrideLayout {{
                layout "{side_by_side}"
                retain_existing_terminal_panes true
                apply_only_to_active_tab true
            }}
        }}
        bind "Alt 2" {{
            OverrideLayout {{
                layout "{stacked}"
                retain_existing_terminal_panes true
                apply_only_to_active_tab true
            }}
        }}
        bind "Alt 4" {{
            OverrideLayout {{
                layout "{grid}"
                retain_existing_terminal_panes true
                apply_only_to_active_tab true
            }}
        }}
    }}
}}
"#,
        side_by_side = quick.side_by_side.display(),
        stacked = quick.stacked.display(),
        grid = quick.grid.display(),
    )
}
```

Use a dedicated helper to render the full config, including F1/F2/F3/F4/F5/F6/F7/F8/F10, Alt+Arrow bindings, F9 layout panel, and Alt+1/Alt+2/Alt+4 direct layout application.

The F9 panel text must be honest:

```text
NoMux Layouts
Alt+1 side-by-side
Alt+2 stacked
Alt+4 grid
CLI: nomux action layout 2x2
```

Do not describe `F9` as a clickable or key-capturing menu in this phase.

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

### Task 7: Implement CLI Layout Action

**Files:**
- Modify: `src/cli.rs`
- Modify: `src/layouts.rs`
- Modify: `src/backend/zellij.rs`
- Test: `tests/cli_smoke.rs`

- [ ] **Step 1: Write failing CLI layout action test**

Add to `tests/cli_smoke.rs`:

```rust
#[test]
fn layout_action_applies_quick_layout_to_active_tab() {
    let home = tempfile::tempdir().unwrap();
    let fake_zellij = fake_zellij_dir_with_log(Some("nomux-running\n"));
    let log_path = fake_zellij.path().join("zellij.log");
    let metadata_dir = home.path().join("workspaces");
    let mut metadata = WorkspaceMetadata::new("running".to_string(), None, "simple".to_string());
    metadata.backend_session = "nomux-running".to_string();
    write_metadata(
        &metadata_dir.join(format!("{}.json", metadata.id)),
        &metadata,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "--workspace", "running", "layout", "2x2"])
        .env("NOMUX_HOME", home.path())
        .env("PATH", fake_zellij.path())
        .env("ZELLIJ", "0")
        .env("NOMUX_FAKE_ZELLIJ_LOG", &log_path)
        .assert()
        .success()
        .stdout(contains("Applied layout 2x2 to running"));

    let log = std::fs::read_to_string(log_path).unwrap();
    assert!(log.contains("action override-layout"));
    assert!(log.contains("quick-2x2.kdl"));
    assert!(log.contains("--retain-existing-terminal-panes"));
    assert!(log.contains("--apply-only-to-active-tab"));
}
```

Run:

```bash
cargo test --test cli_smoke layout_action_applies_quick_layout_to_active_tab
```

Expected: fails because `nomux action layout` does not exist.

- [ ] **Step 2: Add layout action types**

In `src/layouts.rs`, add:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickLayout {
    TwoByOne,
    OneByTwo,
    TwoByTwo,
}
```

Add a helper on `QuickLayoutPaths`:

```rust
impl QuickLayoutPaths {
    pub fn path_for(&self, layout: QuickLayout) -> &Path {
        match layout {
            QuickLayout::TwoByOne => &self.side_by_side,
            QuickLayout::OneByTwo => &self.stacked,
            QuickLayout::TwoByTwo => &self.grid,
        }
    }
}
```

In `src/cli.rs`, add to `ActionCommand`:

```rust
Layout {
    shape: String,
},
```

- [ ] **Step 3: Parse layout shape**

Add to `src/cli.rs`:

```rust
fn parse_quick_layout(value: &str) -> Result<QuickLayout> {
    match value {
        "2x1" => Ok(QuickLayout::TwoByOne),
        "1x2" => Ok(QuickLayout::OneByTwo),
        "2x2" => Ok(QuickLayout::TwoByTwo),
        other => bail!("unknown layout '{other}'; expected 2x1, 1x2, or 2x2"),
    }
}
```

- [ ] **Step 4: Add backend method**

Implement in `src/backend/zellij.rs` using the materialized quick layout path:

```rust
pub fn override_layout(&self, _session: &str, layout_path: &Path) -> anyhow::Result<()> {
    let status = self
        .command()
        .args([
            "action",
            "override-layout",
            layout_path.to_str().context("layout path must be utf-8")?,
            "--retain-existing-terminal-panes",
            "--apply-only-to-active-tab",
        ])
        .status()?;
    if !status.success() {
        anyhow::bail!("zellij action override-layout exited with {status}");
    }
    Ok(())
}
```

Do not route quick-layout application through `ActionBackend`; it needs a
materialized layout path and is clearer as a CLI/backend operation.

- [ ] **Step 5: Wire CLI action**

In `run_action`, handle:

```rust
ActionCommand::Layout { shape } => {
    let quick = materialize_quick_layouts(&NomuxPaths::resolve()?)?;
    let layout_path = quick.path_for(parse_quick_layout(&shape)?);
    backend.override_layout(&metadata.backend_session, layout_path)?;
    println!("Applied layout {shape} to {}", metadata.display_name);
    return Ok(());
}
```

Use a helper such as `QuickLayoutPaths::path_for` to avoid duplicate path matching.

- [ ] **Step 6: Run focused test**

```bash
cargo test --test cli_smoke layout_action_applies_quick_layout_to_active_tab
```

Expected: pass.

- [ ] **Step 7: Commit**

```bash
git add src/cli.rs src/layouts.rs src/backend/zellij.rs tests/cli_smoke.rs
git commit -m "feat: add quick layout action"
```

---

## Phase 5: Make Mouse Config Real

### Task 8: Apply `ui.mouse` To Generated Zellij Config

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

#[test]
fn zellij_config_binds_f12_to_toggle_mouse_mode() {
    let temp_dir = tempfile::tempdir().unwrap();
    let paths = NomuxPaths::from_home(temp_dir.path().to_path_buf());
    let config_path = layouts::materialize_zellij_config(&paths, MouseMode::Auto).unwrap();
    let config = std::fs::read_to_string(config_path).unwrap();
    assert!(config.contains("bind \"F12\" { ToggleMouseMode; }"));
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

Update the `src/cli.rs` imports to include `MouseMode` from `nomux::config`.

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
bind "F12" { ToggleMouseMode; }
```

or:

```kdl
mouse_mode false
bind "F12" { ToggleMouseMode; }
```

- [ ] **Step 4: Update help/docs**

README text:

```text
Mouse: when enabled, Zellij can handle pane focus and pane-border resizing in terminals that support it. Mouse wheel behavior depends on the terminal, Zellij mode, and the focused program. Press F12 to toggle mouse mode temporarily if selection/copy gets in the way. Hold Shift when selecting or copying terminal text. Static fallback labels are not clickable; the app-shell plugin is the clickable menu path when its WASM artifact is installed and validated.
```

In `nomux help terminal`, include:

```rust
println!("  F12 toggles Zellij mouse mode for this client.");
println!("  Click panes to focus and drag borders to resize when your terminal/backend supports it.");
println!("  Keyboard fallback: Alt+Arrow or F7 changes focus without mouse.");
println!("  Mouse wheel behavior depends on terminal, Zellij mode, and the focused program.");
println!("  Hold Shift to let the terminal select/copy text while mouse mode is enabled.");
println!("  Durable fallback: set `mouse = \"disabled\"` if this terminal makes copy/scrollback painful.");
println!("  This is keybinding-only; Zellij 0.43.1 has no `zellij action toggle-mouse-mode` CLI fallback.");
```

In `nomux doctor`, include a non-authoritative mouse section:

```rust
println!("Mouse:");
println!("  configured mouse mode: {}", mouse_mode_label(config.ui.mouse));
println!("  live capture: unknown; press F12 inside a NoMux workspace to toggle it for the current client");
println!("  fallback: set `mouse = \"disabled\"` if selection/copy is more important than click/drag pane control");
```

Do not report "mouse works" or "mouse is currently on" from `doctor`; a
non-attached command cannot know what the current terminal client is doing.
Use a small helper such as `mouse_mode_label(MouseMode) -> &'static str` rather
than relying on `MouseMode` implementing `Display`.

- [ ] **Step 5: Run focused tests**

```bash
cargo test --test layout_resolution
cargo test --test cli_smoke action_bar_remains_keyboard_first_when_mouse_is_disabled
cargo test --test cli_smoke contextual_help_terminal_fallbacks_are_discoverable
cargo test --test cli_smoke doctor_prints_actionable_sections
```

Expected: pass.

- [ ] **Step 6: Commit**

```bash
git add src/layouts.rs src/cli.rs src/commands/doctor.rs tests/layout_resolution.rs tests/cli_smoke.rs README.md
git commit -m "feat: apply mouse mode to nomux sessions"
```

### Task 8a: Make Mouse Troubleshooting Discoverable

**Files:**
- Modify: `src/cli.rs`
- Modify: `src/commands/doctor.rs`
- Modify: `README.md`
- Modify: `scripts/manual/ssh_validation.md`
- Modify: `scripts/manual/validation_report.sh`
- Test: `tests/cli_smoke.rs`

- [ ] **Step 1: Add help/doctor assertions**

Extend `contextual_help_terminal_fallbacks_are_discoverable` and
`doctor_prints_actionable_sections` to assert:

```rust
.stdout(contains("Mouse:"))
.stdout(contains("configured mouse mode"))
.stdout(contains("live capture: unknown"))
.stdout(contains("Keyboard fallback: Alt+Arrow or F7"))
.stdout(contains("mouse = \"disabled\""))
```

- [ ] **Step 2: Add a concise mouse troubleshooting section**

`nomux help terminal` should answer:

```text
Mouse not behaving?
  F12 toggles Zellij mouse mode for this client.
  Keyboard fallback: Alt+Arrow or F7 changes focus.
  Hold Shift to select/copy text while mouse mode is enabled.
  Set mouse = "disabled" if this terminal needs normal selection by default.
  NoMux cannot detect live mouse capture state from a detached CLI command yet.
```

`nomux doctor` should show the configured mouse mode and the same caveat without
trying to test mouse events.

- [ ] **Step 3: Add validation rows for terminal-specific mouse capability**

Record each target terminal as one of:

```text
Mouse focus: works / does not work / not tested
Mouse border resize: works / does not work / not tested
Mouse wheel: terminal scrollback / pane app / inconsistent / not tested
Shift-copy: works / terminal-specific exception / not tested
F12 toggle: works / intercepted / not tested
Durable fallback: mouse = "disabled" confirmed / not tested
```

- [ ] **Step 4: Run focused checks**

```bash
cargo test --test cli_smoke contextual_help_terminal_fallbacks_are_discoverable
cargo test --test cli_smoke doctor_prints_actionable_sections
scripts/manual/validation_report.sh --self-test
```

- [ ] **Step 5: Commit**

```bash
git add src/cli.rs src/commands/doctor.rs tests/cli_smoke.rs README.md scripts/manual/ssh_validation.md scripts/manual/validation_report.sh
git commit -m "docs: make mouse troubleshooting discoverable"
```

---

## Phase 6: Make Close Pane Safer

### Task 9: Stop Presenting Close As A Normal Action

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

## Phase 7: Mission UX Hardening

### Task 10: Add Context-Aware Action Bar Rendering

**Files:**
- Modify: `src/cli.rs`
- Modify: `src/control/render.rs`
- Test: `tests/control_executor.rs`
- Test: `tests/cli_smoke.rs`
- Docs: `README.md`

- [ ] **Step 1: Write failing context render tests**

Add to `tests/control_executor.rs`:

```rust
use nomux::control::render::{render_action_bar_with_context, ActionBarContext};

#[test]
fn action_bar_shows_truthful_workspace_context() {
    let bar = render_action_bar_with_context(
        &nomux::control::actions::essential_actions(),
        ActionBarContext {
            workspace: Some("dev".to_string()),
            pane_count: Some(3),
            mouse_enabled: Some(true),
        },
        120,
        GlyphMode::Unicode,
    );

    assert!(bar.contains("NoMux dev"));
    assert!(bar.contains("3 panes"));
    assert!(bar.contains("mouse on"));
    assert!(bar.contains("F1 Help"));
    assert!(bar.contains("F10 Leave"));
}

#[test]
fn action_bar_does_not_show_unknown_pane_count() {
    let bar = render_action_bar_with_context(
        &nomux::control::actions::essential_actions(),
        ActionBarContext {
            workspace: Some("dev".to_string()),
            pane_count: None,
            mouse_enabled: None,
        },
        80,
        GlyphMode::Ascii,
    );

    assert!(bar.contains("NoMux dev"));
    assert!(!bar.contains("panes"));
    assert!(bar.contains("F1 Help"));
    assert!(bar.contains("F10 Leave"));
}
```

Run:

```bash
cargo test --test control_executor action_bar_shows_truthful_workspace_context
```

Expected: fails because `ActionBarContext` and `render_action_bar_with_context` do not exist.

- [ ] **Step 2: Implement context struct and renderer**

Add to `src/control/render.rs`:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActionBarContext {
    pub workspace: Option<String>,
    pub pane_count: Option<usize>,
    pub mouse_enabled: Option<bool>,
}

pub fn render_action_bar_with_context(
    actions: &[ActionLabel],
    context: ActionBarContext,
    width: usize,
    glyphs: GlyphMode,
) -> String {
    let separator = match glyphs {
        GlyphMode::Unicode => " | ",
        GlyphMode::Ascii => " | ",
    };
    let mut prefix_parts = vec![match context.workspace {
        Some(workspace) if !workspace.trim().is_empty() => format!("NoMux {workspace}"),
        _ => "NoMux".to_string(),
    }];

    if let Some(count) = context.pane_count {
        let noun = if count == 1 { "pane" } else { "panes" };
        prefix_parts.push(format!("{count} {noun}"));
    }
    if let Some(mouse_enabled) = context.mouse_enabled {
        prefix_parts.push(if mouse_enabled { "mouse on" } else { "mouse off" }.to_string());
    }

    let control_bar = render_action_bar(actions, width, glyphs);
    let controls = control_bar
        .strip_prefix("NoMux")
        .map(str::trim_start_matches)
        .unwrap_or(control_bar.as_str());
    let candidate = format!("{}{}{}", prefix_parts.join(separator), separator, controls);

    if candidate.chars().count() <= width {
        candidate
    } else {
        render_action_bar(actions, width, glyphs)
    }
}
```

- [ ] **Step 3: Add explicit CLI inputs for known context**

In `src/cli.rs`, extend `ActionCommand::Bar`:

```rust
Bar {
    #[arg(long, default_value_t = 80)]
    width: usize,
    #[arg(long)]
    ascii: bool,
    #[arg(long)]
    workspace_name: Option<String>,
    #[arg(long)]
    pane_count: Option<usize>,
    #[arg(long)]
    mouse: Option<String>,
}
```

When either context field is passed, call `render_action_bar_with_context`.
When neither field is passed, keep the current `render_action_bar` behavior.
Parse `--mouse on|enabled|true` as `Some(true)` and
`--mouse off|disabled|false` as `Some(false)`. Reject unknown values with a
clear error that tells the user to use `on` or `off`.

Do not infer live pane count from Zellij in this task. The count is only safe
when supplied by metadata, a layout generator, or a future event receiver.
Apply the same rule to mouse state: render it only when supplied by config,
layout generation, CLI preview arguments, or a future event receiver.

- [ ] **Step 4: Add CLI context test**

Add to `tests/cli_smoke.rs`:

```rust
#[test]
fn action_bar_accepts_explicit_workspace_context() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args([
        "action",
        "bar",
        "--width",
        "120",
        "--workspace-name",
        "dev",
        "--pane-count",
        "3",
        "--mouse",
        "on",
    ])
    .env("PATH", "")
    .assert()
    .success()
    .stdout(contains("NoMux dev"))
    .stdout(contains("3 panes"))
    .stdout(contains("mouse on"))
    .stdout(contains("F1 Help"))
    .stdout(contains("F10 Leave"));
}
```

Add a parser guard:

```rust
#[test]
fn action_bar_rejects_unknown_mouse_context() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["action", "bar", "--mouse", "maybe"])
        .env("PATH", "")
        .assert()
        .failure()
        .stderr(contains("expected on or off"));
}
```

- [ ] **Step 5: Run focused tests**

```bash
cargo test --test control_executor action_bar_shows_truthful_workspace_context action_bar_does_not_show_unknown_pane_count
cargo test --test cli_smoke action_bar_accepts_explicit_workspace_context
cargo test --test cli_smoke action_bar_rejects_unknown_mouse_context
```

Expected: pass.

- [ ] **Step 6: Commit**

```bash
git add src/cli.rs src/control/render.rs tests/control_executor.rs tests/cli_smoke.rs README.md
git commit -m "feat: show workspace context in action bar"
```

### Task 11: Enforce Action Parity Across Keys, Help, Palette, And CLI

**Files:**
- Modify: `src/cli.rs`
- Test: `tests/cli_smoke.rs`
- Docs: `README.md`

- [ ] **Step 1: Write failing parity test**

Add to `tests/cli_smoke.rs`:

```rust
#[test]
fn visible_controls_have_cli_and_help_fallbacks() {
    let mut help = Command::cargo_bin("nomux").unwrap();
    help.args(["help", "actions"])
        .assert()
        .success()
        .stdout(contains("F2"))
        .stdout(contains("nomux action new-shell"))
        .stdout(contains("F3"))
        .stdout(contains("nomux action split-right"))
        .stdout(contains("F4"))
        .stdout(contains("nomux action split-down"))
        .stdout(contains("F7"))
        .stdout(contains("nomux action focus-next"))
        .stdout(contains("F8"))
        .stdout(contains("nomux action zoom"))
        .stdout(contains("F9"))
        .stdout(contains("nomux action layout 2x2"))
        .stdout(contains("F10"))
        .stdout(contains("Return later with: nomux"));
}
```

Run:

```bash
cargo test --test cli_smoke visible_controls_have_cli_and_help_fallbacks
```

Expected: fails until help text includes every visible action and fallback.

Add a palette parity test:

```rust
#[test]
fn palette_exposes_visible_layout_and_focus_actions() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["palette", "--query", "layout"])
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("layout"))
        .stdout(contains("nomux action layout 2x2"))
        .stdout(contains("nomux layout preview grid"));

    let mut focus = Command::cargo_bin("nomux").unwrap();
    focus
        .args(["palette", "--query", "focus"])
        .env("PATH", "")
        .assert()
        .success()
        .stdout(contains("nomux action focus-next"))
        .stdout(contains("nomux action focus left"));
}
```

Run:

```bash
cargo test --test cli_smoke palette_exposes_visible_layout_and_focus_actions
```

Expected: fails until palette entries include layout and directional focus fallbacks.

- [ ] **Step 2: Update action help to show every fallback**

In `src/cli.rs::print_help_topic`, make `actions` help include:

```rust
println!("Visible controls and command fallbacks");
println!("  F2 New Pane       nomux action new-shell");
println!("  F3 Split Right    nomux action split-right");
println!("  F4 Split Down     nomux action split-down");
println!("  Alt+Arrow Focus   nomux action focus <left|right|up|down>");
println!("  F7 Focus Next     nomux action focus-next");
println!("  F8 Zoom           nomux action zoom");
println!("  F9 Layouts        nomux action layout 2x2");
println!("  F10 Leave         Return later with: nomux");
println!("  F6 Close Pane     nomux action close-pane --yes");
println!("Danger: close pane may terminate the command running there.");
```

- [ ] **Step 3: Add palette rows for visible controls**

In `src/cli.rs::action_palette_entries`, add entries for:

```rust
PaletteEntry {
    kind: "action",
    label: "layout-2x2".to_string(),
    command: "nomux action layout 2x2".to_string(),
    executable: PaletteExecutable::Action(ActionCommand::Layout {
        shape: "2x2".to_string(),
    }),
}
PaletteEntry {
    kind: "action",
    label: "focus-left".to_string(),
    command: "nomux action focus left".to_string(),
    executable: PaletteExecutable::Action(ActionCommand::Focus {
        direction: "left".to_string(),
    }),
}
```

Also add `layout-2x1`, `layout-1x2`, `focus-right`, `focus-up`, and
`focus-down` rows so users can discover the full set from fuzzy search.

- [ ] **Step 4: Run focused tests**

```bash
cargo test --test cli_smoke visible_controls_have_cli_and_help_fallbacks
cargo test --test cli_smoke palette_exposes_visible_layout_and_focus_actions
```

Expected: pass after the help and palette rows are complete.

- [ ] **Step 5: Commit**

```bash
git add src/cli.rs tests/cli_smoke.rs README.md
git commit -m "docs: align visible controls with CLI fallbacks"
```

### Task 12: Add Recovery And Accessibility Validation

**Files:**
- Modify: `src/cli.rs`
- Modify: `README.md`
- Modify: `scripts/manual/ssh_validation.md`
- Modify: `docs/dogfood-matrix.md`
- Test: `tests/cli_smoke.rs`

- [ ] **Step 1: Write failing terminal help test**

Add to `tests/cli_smoke.rs`:

```rust
#[test]
fn terminal_help_covers_accessibility_and_recovery() {
    let mut cmd = Command::cargo_bin("nomux").unwrap();
    cmd.args(["help", "terminal"])
        .assert()
        .success()
        .stdout(contains("NO_COLOR=1 nomux doctor"))
        .stdout(contains("TERM=dumb nomux doctor"))
        .stdout(contains("unicode = \"ascii\""))
        .stdout(contains("mouse = \"disabled\""))
        .stdout(contains("Hold Shift"))
        .stdout(contains("nomux command history"))
        .stdout(contains("F-keys not working?"));
}
```

Run:

```bash
cargo test --test cli_smoke terminal_help_covers_accessibility_and_recovery
```

Expected: fails until terminal help includes the missing guidance.

- [ ] **Step 2: Update terminal help**

In `src/cli.rs::print_help_topic`, make `terminal` help include:

```rust
println!("F-keys not working?");
println!("  nomux help actions");
println!("  nomux action split-right");
println!("  nomux action split-down");
println!("  nomux action focus-next");
println!("Accessibility and fallback checks:");
println!("  NO_COLOR=1 nomux doctor");
println!("  TERM=dumb nomux doctor");
println!("  unicode = \"ascii\"");
println!("  mouse = \"disabled\"");
println!("Mouse and copy:");
println!("  Click panes to focus and drag borders to resize when supported.");
println!("  Mouse wheel behavior depends on terminal, Zellij mode, and focused program.");
println!("  Hold Shift to let the terminal select/copy text.");
println!("Recovery:");
println!("  nomux command history");
println!("  Re-run saved commands with `nomux command run <name>`.");
```

- [ ] **Step 3: Update manual validation rows**

Add validation rows:

```text
No-color rendering
ASCII/unicode fallback
Small terminal density
Visible CLI fallback for each key
Recent command recovery
Post-leave reconnect understanding
```

- [ ] **Step 4: Run focused tests**

```bash
cargo test --test cli_smoke terminal_help_covers_accessibility_and_recovery
```

Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add src/cli.rs tests/cli_smoke.rs README.md scripts/manual/ssh_validation.md docs/dogfood-matrix.md
git commit -m "docs: add terminal fallback and recovery guidance"
```

---

## Phase 8: Validate In Real Terminals

### Task 13: Extend Manual Validation For Controls And Mouse

**Files:**
- Modify: `scripts/manual/ssh_validation.md`
- Modify: `scripts/manual/validation_report.sh`
- Modify: `docs/dogfood-matrix.md`
- Modify: `docs/validation-log.md`

- [ ] **Step 1: Add validation rows**

Add rows for:

```text
Bare nomux starts a workspace when none exist
Bare nomux attaches the only running workspace
Bare nomux shows chooser for multiple running workspaces
Chooser Enter attaches the first row
Chooser number attaches the selected row
Chooser N starts a new workspace
Chooser D shows doctor output
Chooser ? shows help
Chooser Q exits without side effects
Chooser invalid input exits without side effects
Backend unavailable default shows warning and doctor guidance
Inside-Zellij bare nomux does not start nested workspace
Visible controls readable
Alt+Arrow focus
F1 help
F9 layout menu
Mouse focus when enabled
Mouse border resize when enabled
Mouse wheel behavior documented
F12 mouse toggle
Shift-copy with mouse enabled
Mouse disabled copy behavior
Action bar preview renders explicit mouse on/off context
Invalid action bar mouse context is rejected
No-color rendering
ASCII/unicode fallback
Visible CLI fallback for each key
Recent command recovery
Post-leave reconnect understanding
```

- [ ] **Step 2: Add exact manual instructions**

Add instructions:

```text
1. Use a clean temporary `NOMUX_HOME`, run bare `nomux`, and confirm it starts a workspace instead of printing only onboarding.
2. Detach, run bare `nomux` again with one running workspace, and confirm it attaches.
3. Create two running workspaces, run bare `nomux`, and confirm the chooser appears with numbered rows.
4. In the chooser, press Enter and confirm row 1 attaches.
5. Reopen the chooser, type a row number, and confirm the selected workspace attaches.
6. Reopen the chooser, type `n`, and confirm a new workspace starts.
7. Reopen the chooser, type `d`, and confirm doctor output is shown.
8. Reopen the chooser, type `?`, and confirm help is shown without side effects.
9. Reopen the chooser, type `q`, and confirm the command exits without creating, attaching, or deleting a workspace.
10. Reopen the chooser, type an invalid value, and confirm it prints valid choices and exits without side effects.
11. Simulate backend failure or remove Zellij from `PATH`, run bare `nomux`, and confirm it shows a backend warning plus `nomux doctor` guidance without creating metadata.
12. From inside a NoMux/Zellij workspace, run bare `nomux` and confirm it does not start a nested workspace.
13. Start `nomux new control-validation`.
14. Confirm the action bar does not use unexplained abbreviations.
15. Press F3 and F4 and confirm the visible pane shape changes.
16. Press Alt+Arrow between panes and record whether focus moves.
17. Press F1 and confirm help opens without losing the workspace.
18. Press F9 and confirm the layout menu is readable.
19. With `mouse = "enabled"`, click panes and record whether focus changes.
20. With `mouse = "enabled"`, drag pane borders and record whether resize works.
21. With `mouse = "enabled"`, use the mouse wheel in shell output and in a scroll-aware program, then record what happens.
22. Press F12 and confirm mouse capture toggles for the current client.
23. Press F12 again and confirm mouse behavior returns.
24. Hold Shift and select text to confirm terminal copy still works.
25. With `mouse = "disabled"`, confirm normal terminal text selection works.
26. Run `nomux action bar --workspace-name dev --pane-count 3 --mouse on --width 120` and confirm mouse state is visible.
27. Run `nomux action bar --mouse maybe` and confirm the error tells the user to use `on` or `off`.
28. Run `NO_COLOR=1 nomux action bar --width 80` and confirm the output is understandable.
29. Run `nomux action bar --width 40 --ascii` and confirm the small fallback still shows help/leave.
30. Confirm `nomux help actions` gives a CLI fallback for each visible key.
31. Run a saved command, close its pane, and confirm `nomux command history` gives the user a recovery clue.
32. Detach/leave and confirm the user can understand how to reconnect with `nomux`.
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

## Phase 9: Package, Install, And Document Final Behavior

### Task 14: Close Install, Release, And Documentation Gaps

**Files:**
- Modify: `install.sh`
- Modify: `.github/workflows/release.yml`
- Modify: `README.md`
- Modify: `plugins/nomux-app-shell/README.md`
- Modify: `docs/assets/nomux-screenshot.svg`
- Modify: `docs/dogfood-matrix.md`
- Modify: `docs/validation-log.md`
- Test: `tests/manual_validation_scripts.rs`

- [ ] **Step 1: Write install-script tests for local source install**

Add tests in `tests/manual_validation_scripts.rs` that prove local development
install is truly one command and does not silently clone the wrong source when
run from this checkout:

```rust
#[test]
fn install_script_documents_local_source_install() {
    let script = std::fs::read_to_string("install.sh").unwrap();
    assert!(script.contains("--source-dir <dir>"));
    assert!(script.contains("NOMUX_SOURCE_DIR"));
    assert!(script.contains("cargo install --path \"$src_dir\" --locked --force"));
    assert!(script.contains("plugins/nomux-app-shell/Cargo.toml"));
}

#[test]
fn readme_documents_one_command_release_and_local_install() {
    let readme = std::fs::read_to_string("README.md").unwrap();
    assert!(readme.contains("curl -fsSL https://raw.githubusercontent.com/oldrichsmejkal/nomux/main/install.sh | sh"));
    assert!(readme.contains("./install.sh --from-source --source-dir ."));
    assert!(readme.contains("You do not need Rust, Cargo, Git, or build tools for the normal install path."));
}
```

Run:

```bash
cargo test --test manual_validation_scripts install_script_documents_local_source_install
cargo test --test manual_validation_scripts readme_documents_one_command_release_and_local_install
```

Expected: fail until `install.sh` supports `--source-dir` and README explains
the local checkout path clearly.

- [ ] **Step 2: Add `--source-dir` to `install.sh`**

Modify `install.sh` to support using the current checkout as the source. Add
`source_dir=""` near the other top-level variables:

```sh
source_dir="${NOMUX_SOURCE_DIR:-}"
```

Update `usage()`:

```text
  --source-dir <dir> Build from an existing checkout with --from-source
```

Update the option parser:

```sh
    --source-dir)
      if [ "$#" -lt 2 ]; then
        echo "ERROR: --source-dir needs a value" >&2
        exit 2
      fi
      source_dir="$2"
      shift 2
      ;;
```

Replace the start of `install_from_source()` with:

```sh
install_from_source() {
  need cargo
  need rustup
  echo "Building and installing NoMux from source."

  if [ "${source_dir:-}" ]; then
    src_dir="$source_dir"
  elif [ -f "./Cargo.toml" ] && [ -d "./src" ]; then
    src_dir="."
  else
    need git
    if [ "$dry_run" -eq 1 ]; then
      src_dir="${TMPDIR:-/tmp}/nomux-source"
    else
      tmp_dir="$(mktemp -d 2>/dev/null || mktemp -d -t nomux-source)"
      trap 'rm -rf "$tmp_dir"' EXIT INT TERM
      src_dir="${tmp_dir}/src"
    fi
    run git clone --depth 1 "$repo_url" "$src_dir"
  fi

  run cargo install --path "$src_dir" --locked --force
  install_app_shell_plugin_from_source "$src_dir"
}
```

Do not require `git` when `--source-dir` or the current checkout is used.

- [ ] **Step 3: Add release packaging tests**

Add tests that keep release packaging and final validation schema aligned with
README install claims:

```rust
#[test]
fn release_workflow_packages_binary_plugin_and_readme() {
    let workflow = std::fs::read_to_string(".github/workflows/release.yml").unwrap();
    assert!(workflow.contains("cargo test --locked"));
    assert!(workflow.contains("cargo test --locked --manifest-path plugins/nomux-app-shell/Cargo.toml"));
    assert!(workflow.contains("cargo build --locked --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release"));
    assert!(workflow.contains("cp \"target/${{ matrix.target }}/release/nomux\" \"$staging/nomux\""));
    assert!(workflow.contains("cp \"plugin-dist/nomux_app_shell.wasm\" \"$staging/nomux_app_shell.wasm\""));
    assert!(workflow.contains("cp README.md \"$staging/README.md\""));
    assert!(workflow.contains("tar -czf \"${staging}.tar.gz\" -C \"$staging\" nomux nomux_app_shell.wasm README.md"));
}

#[test]
fn dogfood_matrix_requires_app_shell_and_install_evidence() {
    let matrix = std::fs::read_to_string("docs/dogfood-matrix.md").unwrap();
    assert!(matrix.contains("App-shell plugin"));
    assert!(matrix.contains("Install behavior"));

    let validation_report = std::fs::read_to_string("scripts/manual/validation_report.sh").unwrap();
    assert!(validation_report.contains("App-shell plugin"));
    assert!(validation_report.contains("Install behavior"));
    assert!(validation_report.contains("plugin menu opens with keyboard and mouse"));
    assert!(validation_report.contains("one-command install or local source install was verified"));

    let release_gate = std::fs::read_to_string("scripts/manual/release_gate.sh").unwrap();
    assert!(release_gate.contains("App-shell plugin"));
    assert!(release_gate.contains("Install behavior"));
}
```

Run:

```bash
cargo test --test manual_validation_scripts release_workflow_packages_binary_plugin_and_readme
cargo test --test manual_validation_scripts dogfood_matrix_requires_app_shell_and_install_evidence
```

Expected: pass if the release workflow already packages all required artifacts;
fix `.github/workflows/release.yml` if it fails. The matrix/schema test should
fail until `docs/dogfood-matrix.md`, `scripts/manual/validation_report.sh`, and
`scripts/manual/release_gate.sh` are updated.

- [ ] **Step 4: Extend validation matrix and release gate schema**

Update `docs/dogfood-matrix.md` coverage table to include these columns before
`Evidence link`:

```text
App-shell plugin
Install behavior
```

Every required real-environment row must have a value for both columns. Use
`N/A` only when the environment genuinely cannot test that column and the
validation-log section explains why.

Update `scripts/manual/validation_report.sh::matrix_result_cells` so generated
rows include placeholders for the new columns:

```bash
printf 'TODO | TODO | N/A | TODO | TODO | TODO | TODO | TODO'
```

for local terminal rows, and:

```bash
printf 'TODO | TODO | TODO | TODO | TODO | TODO | TODO | TODO'
```

for SSH/nested rows.

Add manual checklist rows to `scripts/manual/validation_report.sh`:

```text
- [ ] App-shell plugin menu opens with keyboard (`Alt+M`) and mouse click when the plugin artifact is installed.
- [ ] App-shell Session menu can list/switch running or exited sessions, or the failure is recorded with fallback commands.
- [ ] App-shell Commands menu can show configured commands/saved prompts, or unvalidated actions are clearly hints/fallbacks.
- [ ] Static fallback strip is used when the plugin artifact is absent and does not look clickable.
- [ ] One-command release install or local source install was verified in this environment.
- [ ] Installed `nomux --version`, `nomux doctor`, and plugin artifact path were recorded.
```

Add matrix evidence rows:

```text
| App-shell plugin | TODO | TODO plugin menu opens with keyboard/mouse or fallback is explicitly validated |
| Install behavior | TODO | TODO one-command install or local source install was verified |
```

Update `scripts/manual/release_gate.sh` self-test fixtures so the expected
columns include `App-shell plugin` and `Install behavior`, and every generated
valid row includes `Pass` or `N/A` for those columns. The gate must continue to
require matching `Matrix Cell Evidence` for any `Pass` cell.

Run:

```bash
cargo test --test manual_validation_scripts dogfood_matrix_requires_app_shell_and_install_evidence
scripts/manual/validation_report.sh --self-test
scripts/manual/release_gate.sh --self-test
```

Expected: pass.

- [ ] **Step 5: Update all public documentation**

Update `README.md` so the first screen remains user-focused and accurate:

```text
NoMux is a visible dashboard for terminal workspaces: run `nomux`, pick or
start the workspace you need, and use the visible menu/keys instead of memorizing
multiplexer shortcuts.
```

Required README facts:

- one-command public release install:

```bash
curl -fsSL https://raw.githubusercontent.com/oldrichsmejkal/nomux/main/install.sh | sh
```

- local checkout/source install:

```bash
./install.sh --from-source --source-dir .
```

- normal release install does not require Rust, Cargo, Git, or build tools,
- source install does require Rust/Cargo/rustup and builds the plugin,
- `nomux` starts, attaches, or shows a chooser depending on workspace state,
- installed plugin provides the clickable app shell when
  `nomux_app_shell.wasm` is available,
- fallback static strip is not clickable,
- unvalidated plugin actions are described as hints/fallbacks, not promises,
- screenshot matches the final visible default UI.

Update `plugins/nomux-app-shell/README.md` so its Runtime Validation section
matches final evidence. It must clearly separate:

- validated clickable behavior,
- validated keyboard behavior,
- hint-only/fallback behavior,
- remaining blocked behavior, if any.

Update `docs/assets/nomux-screenshot.svg` or replace it with a current
screenshot asset so the GitHub README first viewport shows the final menu/bar
state. If using an SVG mock, keep it faithful to the actual rendered labels and
do not show clickability unless the plugin is installed and validated.

- [ ] **Step 6: Run documentation consistency tests**

```bash
cargo test --test manual_validation_scripts install_script_documents_local_source_install
cargo test --test manual_validation_scripts readme_documents_one_command_release_and_local_install
cargo test --test manual_validation_scripts release_workflow_packages_binary_plugin_and_readme
cargo test --test manual_validation_scripts dogfood_matrix_requires_app_shell_and_install_evidence
```

Expected: pass.

- [ ] **Step 7: Verify one-command paths**

Run:

```bash
./install.sh --dry-run
./install.sh --from-source --source-dir . --dry-run
```

Expected:

- first command prints the GitHub release asset URL for the current platform and
  the install target for `nomux` plus `nomux_app_shell.wasm`,
- second command prints local `cargo install --path . --locked --force`,
  `rustup target add wasm32-wasip1`, plugin build, and plugin install commands,
- neither dry run mutates the filesystem beyond temporary directories.

- [ ] **Step 8: Install final build on this box**

Run from the final committed checkout:

```bash
./install.sh --from-source --source-dir .
hash -r
nomux --version
nomux doctor
```

Expected:

- `nomux --version` reports the final package version,
- `command -v nomux` points to the configured install directory,
- the app-shell plugin exists under the NoMux data home:

```bash
test -f "${NOMUX_HOME:-${XDG_DATA_HOME:-$HOME/.local/share}/nomux}/plugins/nomux_app_shell.wasm" || test -f "$HOME/Library/Application Support/nomux/plugins/nomux_app_shell.wasm"
```

- `nomux doctor` passes or reports only known environment prerequisites such as
  missing `zellij`.

- [ ] **Step 9: Clean stale probe sessions and metadata**

List sessions:

```bash
nomux sessions
```

For stale probe rows created during implementation, run:

```bash
nomux cleanup <name> --yes
```

For running probe rows that are no longer needed, run:

```bash
nomux kill <name> --yes
```

Do not remove user workspaces. If a probe row cannot be safely removed, record
its name and reason in `docs/validation-log.md`.

- [ ] **Step 10: Update validation records**

Append a validation-log section recording:

```text
## <date> Final Install And Documentation Closure

Commands:
- cargo fmt --check
- cargo test
- cargo test --test manual_validation_scripts install_script_documents_local_source_install
- cargo test --test manual_validation_scripts readme_documents_one_command_release_and_local_install
- cargo test --test manual_validation_scripts release_workflow_packages_binary_plugin_and_readme
- ./install.sh --dry-run
- ./install.sh --from-source --source-dir . --dry-run
- ./install.sh --from-source --source-dir .
- nomux --version
- nomux doctor
- nomux sessions

Outcome:
- Overall: Pass
- Installed binary: <path>
- Plugin artifact: <path>
- App-shell plugin validation: <pass/blocked/scope>
- Install behavior validation: <pass/blocked/scope>
- Stale probes cleaned: <yes/no/list>
- Documentation updated: README, plugin README, screenshot, install script, release workflow
```

Update `docs/dogfood-matrix.md` if the final attached validation closes any
required row.

- [ ] **Step 11: Run final verification**

```bash
cargo fmt --check
cargo test
cargo test --test manual_validation_scripts dogfood_matrix_requires_app_shell_and_install_evidence
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
scripts/manual/preflight_validation.sh --dry-run
scripts/manual/validation_report.sh --self-test
scripts/manual/release_gate.sh --self-test
```

Expected: pass.

- [ ] **Step 12: Commit**

```bash
git add install.sh .github/workflows/release.yml README.md plugins/nomux-app-shell/README.md docs/assets/nomux-screenshot.svg docs/dogfood-matrix.md docs/validation-log.md tests/manual_validation_scripts.rs
git commit -m "chore: close install and documentation readiness"
```

---

## Logical Additions Beyond The Original Request

1. **F1 Help should exist.** A discoverable interface needs the universal help affordance.
2. **Use "Leave" in the bar, keep "detach" in detail.** Users want to leave without killing work; experts can still see the exact term.
3. **Expose Alt+Arrow focus.** Cycling with `F7` is acceptable fallback, but directional movement is the mental model users expect from pane grids.
4. **Do not overpromise mouse.** Mouse focus/resize can ride on Zellij; static fallback labels are not clickable, and app-shell clickability must be backed by plugin validation.
5. **Make close visibly dangerous.** Closing panes is not equivalent to focus or zoom.
6. **Add real terminal validation.** Function keys, Alt+Arrow, and mouse behavior vary across terminals, SSH, and nested multiplexers.
7. **Keep context visible.** Workspace name, pane count when known, mouse mode, help, and leave/reconnect should be visible without opening docs.
8. **Make every visible action reachable another way.** If a key fails, users need the matching CLI command and help/palette path.
9. **Design for recovery.** NoMux cannot undo arbitrary terminal work, but it can expose recent NoMux-launched commands and make close/leave consequences clear.
10. **Validate accessibility modes.** No-color, ASCII, small terminal, mouse-disabled, SSH, and nested mux paths are not edge cases for this product.

## Verification Checklist

Run before claiming implementation complete:

```bash
cargo fmt --check
cargo test
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
scripts/manual/preflight_validation.sh --dry-run
scripts/manual/validation_report.sh --self-test
scripts/manual/release_gate.sh --self-test
./install.sh --dry-run
./install.sh --from-source --source-dir . --dry-run
```

Run in real terminals before release-ready claims:

```bash
scripts/manual/preflight_validation.sh
```

Then complete the human-attached validation rows for Linux/macOS local terminals, SSH, nested mux, small terminal, no-color rendering, ASCII rendering, copy/scrollback, F-key behavior, Alt+Arrow behavior, app-shell plugin menu behavior, mouse behavior, CLI fallback parity, install behavior, and recovery guidance.

## Self-Review

- Spec coverage: Covers clearer controls, visual panels, friendly bare-`nomux` start/attach/chooser behavior, non-interactive command safety, 2-pane and 4-pane layouts, pane selection, mouse startup config, temporary F12 mouse toggle, close-pane safety, live context, command fallback parity, recovery guidance, accessibility modes, app-shell plugin validation, one-command install, final local install, docs, and validation.
- Placeholder scan: No placeholder sections remain; each phase has concrete files, tests, and commands.
- Type consistency: Existing names are preserved where known: `MouseMode`, `materialize_zellij_config`, `render_action_bar`, `ActionCommand`, `SplitDirection`, `PaneDirection`.
- Risk: `F1` help and `F9` layout menu use Zellij `Run`/`OverrideLayout` behavior and must be validated against the installed Zellij version. If KDL syntax differs, keep the user-facing model but adjust generated KDL to the version-supported form.
