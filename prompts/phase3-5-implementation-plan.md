# Phase 3.5 App Shell Menu Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use `superpowers:subagent-driven-development` (recommended) or `superpowers:executing-plans` to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the Phase 3.5 app-shell UI in controlled slices: first a compact fallback bar, then a minimal clickable Zellij plugin proof, then the real top menu, bottom status, session picker, and later user-defined menu entries.

**Architecture:** Keep the Rust CLI as the source of truth for NoMux actions, metadata, config, and fallback rendering. Add a small Zellij plugin as an optional control surface only; it renders menu/status UI and dispatches existing NoMux/Zellij actions, but it does not inspect terminal output or become a daemon. Keep plugin mode and static fallback mode separate so SSH, nested muxes, and `mouse = "disabled"` remain usable.

**Tech Stack:** Rust 2021, `clap`, `serde`, `serde_json`, `toml`, Zellij 0.43.x layouts/actions/plugins, optional `zellij-tile` Rust plugin crate, shell/manual validation scripts, and the WASM/WASI target proven during the plugin spike.

---

## Source Documents

- Product spec: `prompts/initial.md`
- Phase spec: `prompts/phase3-5-app-shell-menu.md`
- Existing implementation plan: `prompts/implementation-plan.md`
- Current fallback renderer: `src/control/render.rs`
- Current layout generation: `src/layouts.rs`
- Current session/lobby CLI surface: `src/cli.rs`
- Current workspace metadata/reporting: `src/commands/workspace.rs`, `src/metadata.rs`

## Implementation Rules

- Do not make the static fallback look clickable.
- Do not remove keyboard-first operation.
- Do not capture or store terminal output, command output, environment variables, or secrets.
- Do not make plugin mode mandatory until fallback mode is compact and usable.
- Do not implement saved prompts or arbitrary user menu entries before the menu MVP and session picker are working.
- Each phase must leave the app usable if the next phase is not implemented.
- Keep plugin dependencies out of the default `cargo test` path until the plugin toolchain is proven. The root CLI must remain buildable and installable as one ordinary binary.
- Treat plugin work as optional until Phase 3.5B proves build target, permissions, focus return, and layout placement.
- Implement reconnect/session picker work as soon as the fallback bar is stable; it is not blocked by the clickable plugin.
- Preserve `?`/Help discoverability from the original spec. If `?` cannot be
  bound reliably in a Zellij mode, keep `F1 Help` visible and explain the
  fallback.
- Treat `[Alt] Menu` as a shorthand label for visible `Alt+<letter>` menu
  accelerators, not as a requirement that bare Alt opens the menu. Bare Alt may
  be impossible or terminal-dependent.
- Do not claim attached/detached/live mouse state unless NoMux can obtain it
  reliably from metadata, backend output, or plugin events.

## File Map

Expected new files:

- `prompts/phase3-5-implementation-plan.md`: this plan.
- `tests/control_executor.rs`: action/status bar rendering tests used by the current CLI/action executor surface.
- `scripts/manual/plugin_layout_probe.sh`: repeatable plugin placement probe.
- `scripts/manual/plugin_mouse_probe.md`: human-attached mouse/focus validation checklist.
- `scripts/manual/plugin_runtime_probe.sh`: attached-Zellij helper that builds
  the plugin artifact and prints/runs the exact start command, without marking
  human observations complete.
- `plugins/nomux-app-shell/Cargo.toml`: optional Zellij plugin crate.
- `plugins/nomux-app-shell/src/lib.rs`: minimal and later real plugin implementation.
- `plugins/nomux-app-shell/README.md`: plugin build/run instructions.
- `layouts/app-shell-probe.kdl`: development/probe layout for plugin panes.

Likely modified files:

- `Cargo.toml`: only for CLI fallback dependencies if needed, not for plugin-only dependencies.
- `src/control/render.rs`: compact fallback render model.
- `src/control/mod.rs`: exports for any new render modules.
- `src/cli.rs`: `nomux action bar` width/watch/style arguments; future session picker command if needed.
- `src/layouts.rs`: action bar command, pane size, optional plugin layout/config integration.
- `layouts/*.kdl`: built-in fallback action pane height/command.
- `tests/layout_contract.rs`: layout expectations.
- `tests/layout_resolution.rs`: materialized layout/config expectations.
- `tests/cli_smoke.rs`: CLI output expectations for lobby/session picker/palette.
- `tests/control_panels.rs`: help/menu hint expectations.
- `README.md`: short user-facing note after features exist.

## Dependency And Workspace Boundaries

The CLI crate is the stable product. The plugin is an optional control surface.

- Do not add the plugin crate as a default workspace member until its target can
  be built in CI and on the release machines.
- Do not make the main `nomux` binary depend on `zellij-tile`.
- If shared labels are needed, prefer a tiny pure-data shared crate or a
  generated JSON/menu definition. Do not make the plugin depend on the full CLI
  crate unless the spike proves that the compile size, target support, and
  dependency graph are acceptable.
- The one-command install path must still install a useful non-plugin NoMux.
  Plugin installation can be an optional later step until packaging is proven.

## Logical Execution Order

The numbered phases below are product phases, not a strict serial dependency
chain.

Recommended execution:

1. Phase 3.5A: compact fallback bar.
2. Phase 3.5E Task E1-E2: startup/session picker improvements, because
   reconnect is a core NoMux promise and does not need the plugin.
3. Phase 3.5B: plugin feasibility spike.
4. Phase 3.5C Task C1-C2: shared menu/action metadata can proceed after A,
   because it is pure CLI data and does not depend on plugin runtime behavior.
5. Phase 3.5C Task C3-C5 and Phase 3.5D: plugin-rendered menu/status only
   after B records attached-terminal feasibility.
6. Phase 3.5E Task E3: reconnect menu metadata and fallback command hints.
7. Phase 3.5E Task E4: plugin session picker surface, only after plugin
   validation and structured session data exist.
8. Phase 3.5F: user-defined entries and saved prompts.

Current execution state as of the last plan review:

- Phase 3.5A is implemented and verified in code-level tests. The default
  fallback now targets the intended app-shell behavior more directly: it shows
  `Session | Pane | Tabs | Layout | Commands | Help`, puts `[F10] Detach`
  first in the action row, and shows `nomux = attach/switch` plus
  `nomux new = new workspace` where width allows.
- Phase 3.5E Task E1-E2 are implemented and verified in code-level tests.
- Phase 3.5B has build/layout probe assets, but real attached-terminal plugin
  validation is still open for mouse delivery, focus return, resize behavior,
  and runtime dispatch.
- Phase 3.5C Task C1-C2 have CLI-side menu metadata and a release projection
  for plugin readiness, but plugin rendering and runtime dispatch are not ready
  to start until Phase 3.5B's attached-terminal evidence is recorded.
- The safe default for autonomous work is: keep static fallback as the product
  default, keep the plugin as an opt-in spike, and do not advertise clickable
  controls as shipped until attached-terminal validation passes.
- Phase 3.5F Task F1, Task F2, and the shared config/menu portion of Task F3
  are implemented and verified in code-level tests.
- The remaining Phase 3.5F runtime work is plugin-gated: executing configured
  commands, inserting/copying saved prompts, and confirmation/prompt UI must
  wait until plugin mouse/focus/resize validation is recorded.

Latest plan-review findings:

- The plan is at a reasonable level of detail for autonomous implementation.
- Remaining plugin tasks are intentionally blocked on real attached-terminal
  evidence, not underspecified.
- The main sequencing risk is starting plugin-rendered menu/status work before
  B3/B4/B5 record mouse delivery, focus return, resize behavior, and placement
  evidence. Do not do that.
- The main non-plugin gap from Phase 3.5F is closed: user-defined command
  entries and saved prompt metadata now render in the shared Commands menu.
  Runtime plugin interaction remains gated.
- The shared menu model now has a CLI JSON export through
  `nomux action menu --json`; this gives plugin/runtime work a tested metadata
  snapshot without coupling the Zellij plugin crate to the full CLI crate.
- `nomux action menu --json --plugin-release` adds a conservative plugin
  release projection. It marks unvalidated runtime actions as `hint_only`,
  `confirmation_required`, `prompt_required`, or `unsupported_for_plugin`
  instead of advertising them as clickable.
- The old C1 concern about hiding unwired `Tabs` entries is superseded for the
  shared CLI model because tab actions are now wired and tested. Plugin release
  rendering still must only show actions it can actually dispatch.
- Historical checklist notes may mention "do not add `StatusContext` yet";
  that was superseded by Phase 3.5D's implemented shared status model.

## Autonomous Execution Guidance

This plan is suitable for subagent-driven execution, but not every task should
run in parallel. Use these work packages:

- Package A: `A1 -> A2 -> A3 -> A4 -> A5 -> A6 -> A7`
  - sequential; all tasks touch fallback rendering/layout behavior.
- Package E-startup: `E1 -> E2`
  - can start after Package A reaches A5 or after A is complete;
  - does not depend on plugin work.
- Package B: `B1 -> B2 -> B3 -> B4 -> B5 -> B6`
  - sequential; each task changes assumptions for the next plugin task.
- Package C-data: `C1 -> C2`
  - can run after Package A because it only defines tested labels, action
    metadata, confirmation metadata, prompt metadata, and the
    `nomux action menu --json` snapshot in the CLI crate.
- Package C-plugin/D: `C3 -> C4 -> C5`, then `D1 -> D2 -> D3`
  - start only after Package B has a recorded attached-terminal outcome.
- Package E-menu: `E3`
  - can run after C1/C2 because it is menu metadata and fallback help text.
- Package E-plugin: `E4`
  - start only after E3, B's dispatch bridge decision, and a structured
    session data path.
- Package F-config/menu: `Task F1 -> Task F2`
  - safe to run after C1/C2 menu metadata and E1/E3 reconnect metadata exist;
  - does not require plugin rendering to be ungated;
  - complete for shared CLI/config/palette/help metadata.
- Package F-prompts/plugin: runtime use of `Task F3` prompts and plugin
  execution of user entries
  - start only after C and E are accepted and confirmation/prompt UI is
    implemented;
  - shared CLI/config/palette/help prompt metadata is already complete.

Subagent safety rules:

- Do not run two implementers against the same files at the same time.
- Give each subagent only the relevant task text, source spec links, and current
  file map.
- Every task must end with:
  - tests run and output summarized,
  - changed files listed,
  - open concerns listed,
  - commit made unless the controller explicitly batches docs-only work.
- After each task, run two reviews:
  1. spec compliance review against `prompts/phase3-5-app-shell-menu.md` and
     this plan,
  2. code quality review for scope, tests, and regressions.
- If a task hits an unproven Zellij/plugin capability, stop that package and
  update the relevant feasibility evidence instead of guessing.

Decision checkpoints requiring controller review before continuing:

- after A5: confirm fallback pane height/command are acceptable before optional
  watch mode; **done:** watch mode was implemented because one-shot output
  would not repaint after parent resize;
- after B2: confirm plugin target/build path is viable;
- after B4: choose placement strategy;
- after B6: choose default plugin enablement or keep fallback default;
- after E1: decide whether timestamp work is in scope or the picker omits
  last-used.

Subagent-ready package boundaries:

- A fallback/status worker may touch `src/control/render.rs`, `src/cli.rs`,
  `src/layouts.rs`, `layouts/*.kdl`, and related layout/render tests.
- Session picker worker may touch `src/control/session_picker.rs`,
  `src/commands/workspace.rs`, `src/cli.rs`, and `tests/session_picker.rs`.
- Plugin spike worker may touch only `plugins/nomux-app-shell/**`,
  `layouts/app-shell-probe*.kdl`, `scripts/manual/plugin_*`, and validation
  docs unless explicitly approved.
- Menu metadata worker may touch `src/control/menu.rs`,
  `src/control/actions.rs`, and `tests/control_menu.rs`.
- Do not dispatch plugin rendering and menu metadata workers concurrently unless
  the controller assigns a clear shared-menu serialization boundary first.
- Packaging/docs worker may touch `README.md`, plugin README, validation logs,
  and release scripts. It must not enable plugin mode by default without the B6
  exit gate.

Autonomous worker handoff checklist:

- Start by reading this plan, `prompts/phase3-5-app-shell-menu.md`, and the
  files listed in the task.
- Confirm whether the task is plugin-gated. If it needs real mouse/focus/resize
  evidence and that evidence is missing, stop and update validation docs instead
  of guessing.
- Add or update tests before behavior changes when the change is executable
  code.
- Keep each worker scoped to one package and one ownership area.
- End every package with:
  - exact tests run,
  - result summary,
  - changed files,
  - unresolved gates,
  - validation-log update when the task changes product behavior or evidence.
- A controller review must compare the result against:
  - user-facing discoverability,
  - keyboard fallback completeness,
  - mouse claims versus actual evidence,
  - one-command install impact,
  - no fake live state.

---

## Phase 3.5A: Static Bar Polish

**Goal:** Make the current non-plugin UI compact, readable, width-aware, and honest about not being clickable.

**Why first:** It improves the app immediately and remains the fallback if plugin mode is unavailable.

### Task A1: Add Render Tests For Current Bar Behavior

**Files:**

- Modify: `tests/control_executor.rs`

- [x] Add tests that lock the desired fallback behavior:
  - wide render includes `NoMux`, workspace/mouse context, `[Alt] Menu`, `[F1/?] Help`, `[F2] New`, `[F3] Split`, `[F4] Split`, `[F10] Detach`;
  - narrow render still includes menu/help/detach recovery, with `[F1] Help` and `[F10] Detach` mandatory;
  - ASCII render contains no box drawing or arrow glyphs;
  - every line is `<= width`;
  - static fallback labels do not include mouse-click wording.

- [x] Run:

```bash
cargo test --test control_executor action_bar
```

Expected before implementation: failing tests because the current renderer still emits sentence-like labels and lacks `[Alt] Menu`.

### Task A2: Introduce Compact Action Bar Rendering

**Files:**

- Modify: `src/control/render.rs`
- Modify: `tests/control_executor.rs`

- [x] Add a compact render path that treats the fallback bar as status plus key hints:

```text
NoMux os/dev mouse:on  [Alt] Menu  [F1/?] Help  [F2] New  [F3] Split→  [F4] Split↓  [F10] Detach
```

- [x] Updated default: render the fallback as a compact app-menu strip rather
      than a shortcut-only row:

```text
NoMux  Session | Pane | Tabs | Layout | Commands | Help  nomux = attach/switch  nomux new = new workspace
[F10] Detach  [F1/?] Help  [F2] New  [F3] Split→  [F4] Split↓  [F6] Close…  [F5] Rename  [F7] Focus  [F8] Zoom  [F9] Layouts
```

- [x] Keep two-row fallback only when it is more readable than truncation:

```text
NoMux os/dev mouse:on  [Alt] Menu  [F1/?] Help  [F10] Detach
More  [F6] Close…  [F7] Focus  [F8] Zoom  [F5] Rename  [F9] Layouts  [F12] Mouse
```

- [x] Preserve `GlyphMode::Ascii`:

```text
NoMux os/dev mouse:on  [Alt] Menu  [F1/?] Help  [F2] New  [F3] Split>  [F4] Splitv  [F10] Detach
```

- [x] Ensure fallback degrades in this order:
  1. two-row app-menu strip plus common actions,
  2. two-row menu groups plus primary actions,
  3. status plus `[F1/?] Help`, `[F10] Detach`,
  4. `[F1] Help  [F10] Detach`,
  5. `F1 F10`.

- [x] Run:

```bash
cargo test --test control_executor action_bar
cargo test --test control_actions
```

Expected: new render tests pass and action labels remain unchanged.

### Task A3: Extract Minimal Fallback Status Inputs

**Files:**

- Modify: `src/control/render.rs`
- Modify: `tests/control_executor.rs`

- [x] Keep fallback status intentionally small:
  - workspace/session display name when passed,
  - configured mouse state when passed,
  - no pane count in fallback until a reliable live source exists,
  - no tab name in static fallback until a reliable source exists.
- [x] Historical note: this task originally avoided a broad shared status model.
      Phase 3.5D later added `StatusContext` deliberately after shared
      fallback/plugin wording became useful. Future work should use the
      implemented model instead of reintroducing ad hoc fallback strings.
- [x] Add tests that unknown context is omitted rather than guessed.

Expected: fallback status is useful but does not fake live state.

### Task A4: Make Width Auto-Detected

**Files:**

- Modify: `src/cli.rs`
- Modify: `tests/cli_smoke.rs`

- [x] Change `nomux action bar` so `--width` is optional.
- [x] Add a width resolver with this precedence:
  1. explicit `--width N`,
  2. terminal-size helper when stdout is attached to a terminal,
  3. `COLUMNS` environment variable when it parses to a positive integer,
  4. fallback `80`.
- [x] If a dependency is used, prefer one small CLI-only dependency and document why in the commit message.
- [x] Add CLI tests:
  - `COLUMNS=42 nomux action bar` emits no line wider than 42;
  - explicit `--width 120` overrides `COLUMNS=42`;
  - invalid `COLUMNS` falls back to 80 without error.

- [x] Run:

```bash
cargo test --test cli_smoke action_bar
```

Expected: width behavior is deterministic and does not require an attached terminal.

### Task A5: Reduce Fallback Pane Height And Update Layout Commands

**Files:**

- Modify: `src/layouts.rs`
- Modify: `layouts/simple.kdl`
- Modify: `layouts/default.kdl`
- Modify: `layouts/dev.kdl`
- Modify: `layouts/grid.kdl`
- Modify: `layouts/monitor.kdl`
- Modify: `tests/layout_contract.rs`
- Modify: `tests/layout_resolution.rs`

- [x] Replace hardcoded `nomux action bar --width 80` with `nomux action bar --watch`.
- [x] Reduce persistent fallback pane from `size=8` to `size=2`.
- [x] Keep `borderless=true`.
- [x] Keep `tail -f /dev/null` only on the fallback path where `nomux` is unavailable; `nomux action bar --watch` owns the normal pane.
- [x] Update `strip_action_bar_pane` to match the new size.
- [x] Update tests that currently assert `size=8`.

- [x] Run:

```bash
cargo test --test layout_contract
cargo test --test layout_resolution
```

Expected: layouts still materialize and no generated layout contains the old `--width 80` command.

### Task A6: Decide Whether Watch Mode Is Worth It

**Files:**

- Modify: `src/cli.rs`
- Modify: `src/control/render.rs`
- Modify: `src/layouts.rs`
- Modify: `tests/cli_smoke.rs`

- [x] First validate whether a one-shot bar plus a `size=2` pane is acceptable.
- [x] Implement `--watch` only if manual validation shows the static bar becomes
      misleading after terminal resize.
- [x] If implemented, keep watch mode small:
  - render immediately,
  - use live terminal width when available,
  - redraw every 500 ms when output changes,
  - rely on normal process termination for SIGTERM/SIGINT.
- [x] Do not add a full TUI event loop for fallback mode.
- [x] Use watch mode in generated fallback action panes only if it is stable in manual validation.

- [x] Add a bounded test or smoke script:

```bash
timeout 2s nomux action bar --watch
```

Expected if implemented: command starts, prints a bar, and exits under timeout without panicking.

### Task A7: Manual Fallback Validation

**Files:**

- Modify: `docs/validation-log.md`
- Modify: `scripts/manual/validation_report.sh` if useful

- [x] Validate generated layouts at 80 columns and a wide terminal.
- [x] Validate small terminal behavior with explicit `COLUMNS` and width tests.
- [x] Validate fallback bar with `mouse = "disabled"`.
- [x] Record evidence and any remaining limitations in `docs/validation-log.md`.

Exit gate for Phase 3.5A: the current NoMux session no longer shows a wasteful 8-row static bar, and the visible fallback always explains how to open the menu/help/detach.

---

## Phase 3.5B: Plugin Feasibility Spike

**Goal:** Prove a minimal custom Zellij plugin can render a top bar, receive keyboard/mouse input, react to resize, show a small dropdown/overlay, and return focus predictably.

**Why second:** The full clickable menu should not be designed around unproven plugin focus and placement assumptions.

### Task B1: Add A Repeatable Layout Placement Probe

**Files:**

- Create: `layouts/app-shell-probe.kdl`
- Create: `scripts/manual/plugin_layout_probe.sh`
- Modify: `tests/manual_validation_scripts.rs`

- [x] Create a probe layout with:
  - one top `zellij:tab-bar` plugin pane,
  - ordinary split terminal panes,
  - one bottom `zellij:status-bar` plugin pane.
- [x] Add a shell script that launches a bounded throwaway Zellij session through `script` or another PTY wrapper and cleans it up.
- [x] Assert the script file exists and is executable in `tests/manual_validation_scripts.rs`.

- [x] Run:

```bash
cargo test --test manual_validation_scripts
scripts/manual/plugin_layout_probe.sh
```

Expected: layout starts, no probe session remains after cleanup.

### Task B2: Scaffold Minimal Plugin Crate

**Files:**

- Create: `plugins/nomux-app-shell/Cargo.toml`
- Create: `plugins/nomux-app-shell/src/lib.rs`
- Create: `plugins/nomux-app-shell/README.md`

- [x] Use the official Zellij Rust plugin path:
  - Rust plugin crate with `crate-type = ["cdylib"]`,
  - `zellij-tile` dependency available through the published Rust plugin API,
  - build target accepted by current Rust.
  - runtime compatibility with installed Zellij 0.43.1 remains a B3 manual
    validation item.
- [x] Before writing plugin logic, prove the local build target:

```bash
rustup target list --installed | rg 'wasm32|wasi|wasip1'
rustup target list | rg 'wasm32.*wasi|wasm32.*wasip1'
```

- [x] If no suitable target is installed, document the exact `rustup target add`
      command and keep plugin build outside the root test path until the target
      is installed.
- [x] Try the target most likely to match current Rust first:
      `wasm32-wasip1`. If Zellij 0.43.x rejects it, try the legacy
      `wasm32-wasi` target if available.
- [x] Implement the smallest plugin:
  - render `NoMux  Session  Pane  Help` in one row,
  - display current render dimensions in debug text only when `debug=true` config is passed,
  - handle `Esc` by closing menu mode if open,
  - handle `Alt+H` or `F1` by opening an internal Help dropdown state,
  - handle a left click on `Help` by opening the same state.

- [x] Build:

```bash
cd plugins/nomux-app-shell
rustup target list --installed
cargo build --target <proven-wasm-target>
```

Update the plugin README with the exact target and command that worked.

Expected: a `.wasm` plugin artifact exists under the target directory.

### Task B3: Prove Plugin Input And Resize

**Files:**

- Modify: `plugins/nomux-app-shell/src/lib.rs`
- Create: `scripts/manual/plugin_mouse_probe.md`

- [x] Subscribe to key and mouse events as required by Zellij plugin API.
- [x] Record internal state transitions:
  - idle,
  - menu open,
  - help dropdown open,
  - confirmation open.
- [x] Render dimensions visibly in probe/debug mode so manual resizing proves `render(rows, cols)` is being called with current values.
- [x] Human validation checklist:
  - click Help opens dropdown,
  - `Alt+H` or `F1` opens dropdown,
  - arrows move selection,
  - Enter activates a harmless item,
  - Esc closes dropdown,
  - after Esc, shell typing works normally,
  - resizing terminal changes rendered width.

- [ ] Run the plugin in a real attached Zellij terminal:

```bash
zellij action start-or-reload-plugin file:plugins/nomux-app-shell/target/<target>/debug/nomux_app_shell.wasm
```

Expected: manual checklist passes or records concrete blocker.

Current evidence: the plugin builds and event handlers are implemented, but
this Codex process is not inside an attached Zellij client, so focus return,
mouse delivery, and resize rendering still require human-attached validation.

### Task B4: Test Placement Options

**Files:**

- Modify: `layouts/app-shell-probe.kdl`
- Modify: `scripts/manual/plugin_layout_probe.sh`
- Modify: `scripts/manual/plugin_mouse_probe.md`
- Modify: `prompts/phase3-5-app-shell-menu.md`

- [x] Test top plugin pane plus normal panes with a bounded launch probe.
- [x] Test bottom plugin/status pane plus normal panes with a bounded launch probe.
- [x] Test top and bottom as two plugin panes with a bounded launch probe.
- [x] Test one plugin pane only, with bottom status omitted, with a bounded launch probe.
- [x] Test a floating plugin pane for dropdown-like overlay with a bounded launch probe.
- [ ] Record which placements feel acceptable and which steal focus or waste space in a real attached terminal.

Expected recommendation after this task:

- default plugin mode uses one top plugin pane only if it is one row,
  borderless, and visually integrated enough to feel like a menu bar rather
  than an ordinary extra terminal pane;
- bottom status is either a separate one-row plugin pane or omitted on small terminals;
- dropdowns use plugin-rendered internal dropdown first, floating overlay only if it behaves better.
- one plugin pane is not assumed to draw both true top and true bottom regions;
  if Zellij only gives a plugin its own pane rectangle, top+bottom requires two
  plugin panes or a top-only status design.

Current evidence: all placement variants have repeatable layout files and
bounded launch probes. Ergonomic judgment, focus stealing, and mouse behavior
still require human-attached validation.

### Task B5: Dispatch One Harmless Zellij/NoMux Action

**Files:**

- Modify: `plugins/nomux-app-shell/src/lib.rs`
- Modify: `plugins/nomux-app-shell/README.md`
- Modify: `scripts/manual/plugin_mouse_probe.md`

- [x] Add one harmless action to prove dispatch:
  - preferred: open a small floating NoMux help/plugin panel if the API allows it cleanly,
  - fallback: open Zellij's built-in `about` plugin floating as the proof,
  - avoid creating/closing real user panes in the spike.
- [x] Document required plugin permissions and why each is needed.
- [ ] Confirm action can be triggered by both keyboard and mouse in a real
      attached terminal.

Current evidence: plugin unit tests prove the `About Probe` menu item maps to
the harmless `zellij:about` floating-plugin dispatch plan and the top-bar click
region maps to the same plan. The plugin builds for `wasm32-wasip1`. Actual
runtime keyboard/mouse triggering still requires attached-terminal validation.

Technical exit gate for Phase 3.5B: one custom plugin menu item is clickable and keyboard-accessible in a real attached Zellij session, resize is proven, focus return is understood, and layout placement choice is recorded.

### Task B6: Decide Plugin Packaging And Default Enablement

**Files:**

- Modify: `plugins/nomux-app-shell/README.md`
- Modify: `README.md`
- Modify: `src/layouts.rs` only if default integration is accepted
- Modify: release workflow files if plugin artifacts will ship with releases

- [x] Record the current packaging decision in `plugins/nomux-app-shell/README.md`
      and `docs/validation-log.md`. Until real attached-terminal validation and
      release packaging are both proven, the decision is:
  - plugin is an optional spike,
  - plugin is not bundled with the one-command installer,
  - plugin is not enabled by default,
  - fallback UI remains the default product surface,
  - advanced users may build the plugin locally for validation only.
- [x] Decide the future packaging path before enabling plugin mode:
  - bundled with the `nomux` binary release,
  - downloaded by installer script,
  - built locally by advanced users only,
  - disabled until packaging is solved.
- [x] Do not enable plugin mode by default unless the one-command install path
      also installs the plugin artifact and NoMux can find it.
- [x] Add a code-level `nomux doctor` plugin section only after a real packaging
      path is chosen. Until then, docs may say "plugin spike optional; fallback
      active" but doctor must not imply it can verify a shipped artifact.
- [ ] If a future packaging path is chosen, add doctor checks for:
  - plugin artifact present,
  - Zellij can load it,
  - fallback mode is active if the plugin is absent.
- [x] Keep static fallback as the default if plugin packaging would make install
      materially harder.
- [x] Add tests for whichever decision is made:
  - if disabled: test README/plugin README/manual docs contain "not enabled by
    default", "not bundled with the one-command installer", and "fallback UI
    remains the default";
  - if enabled: test generated layouts reference the plugin only when the
    artifact path is discoverable and fallback layouts still exist.

Expected: the product can still honestly advertise one-command install.

Product exit gate for Phase 3.5B: the team knows both whether the plugin works
and whether it can be shipped without weakening NoMux's install story.

---

## Phase 3.5C: Top Menu MVP

**Goal:** Ship the first real clickable/keyboard top menu with common NoMux operations in logical menus.

### Task C1: Define Shared Menu Model

**Files:**

- Create: `src/control/menu.rs`
- Modify: `src/control/mod.rs`
- Create: `tests/control_menu.rs`
- Modify: `plugins/nomux-app-shell/src/lib.rs`

- [x] Add menu data structures in the CLI crate:
  - `MenuBar`,
  - `MenuCategory`,
  - `MenuItem`,
  - `MenuAction`,
  - `ShortcutHint`,
  - `DangerLevel`.
- [x] Categories for MVP:
  - Session,
  - Pane,
  - Tabs,
  - Layout,
  - Commands,
  - Help.
- [x] Add tests that assert:
  - every clickable item has a keyboard label or palette equivalent,
  - dangerous items are marked,
  - top-level category order matches the spec,
  - no category uses backend jargon as the visible label.
- [x] The original `Tabs` warning is superseded for the shared model: tab
      actions are now wired and covered by `tabs_menu_maps_wired_tab_actions`.
      Plugin release rendering must still hide anything it cannot dispatch in
      the runtime bridge.
- [x] Keep future plugin release rendering honest:
  - release plugin rendering must hide or visibly disable any action its runtime
    bridge cannot dispatch,
  - dev/debug rendering may show disabled future entries only if they are
    visibly marked as not wired,
  - do not advertise clickable plugin controls as shipped until B3/B4/B5 manual
    validation records real attached-terminal behavior.
- [x] Add a plugin-crate fixture and tests for
      `nomux action menu --json --plugin-release` shape:
  - representative fixture covers `enabled`, `hint_only`,
    `confirmation_required`, `prompt_required`, and
    `unsupported_for_plugin`,
  - unsupported items are hidden from plugin preview rendering,
  - hint/confirmation/prompt items render as fallback or gated text,
  - JSON parsing remains test-only so the shipped plugin path does not gain a
    new runtime dependency.
- [x] Add a serialization/generation path only if the plugin cannot safely
      share the pure data model directly. `nomux action menu --json` now exports
      the config-aware shared model for future plugin/runtime consumption
      without making the plugin crate depend on the full CLI crate.

Expected: CLI and plugin can share labels/actions instead of duplicating strings.

### Task C2: Wire Menu Items To Existing Actions

**Files:**

- Modify: `src/control/menu.rs`
- Modify: `src/control/actions.rs`
- Modify: `tests/control_menu.rs`
- Modify: `tests/control_actions.rs`

- [x] Map MVP menu items:
  - `Pane -> New Shell` to `nomux action new-shell`,
  - `Pane -> Split Right` to `nomux action split-right`,
  - `Pane -> Split Down` to `nomux action split-down`,
  - `Pane -> Close Pane...` to existing close confirmation path,
  - `Pane -> Rename Pane` to existing rename path,
  - `Pane -> Zoom` to `nomux action zoom`,
  - `Pane -> Focus Next` to `nomux action focus-next`,
  - `Layout -> 2x1`, `1x2`, `2x2` to existing layout actions,
  - `Commands -> Saved Commands` to existing command picker/list,
  - `Help -> Help` to existing help panel.
- [x] Tabs can be shown in the menu only after Task C4 wires tab actions. Before that, disabled tab items must explain "coming after tab action wiring" in dev builds only; release builds should not show disabled promises.
- [x] Represent destructive and prompted flows explicitly in metadata:
  - close pane uses confirmation metadata instead of direct execution,
  - rename pane uses prompt metadata with a clear input label,
  - plugin dispatch must not execute these until confirmation/prompt UI exists.
- [ ] Add executor-level tests only after a dispatch bridge exists. Current C2
      scope intentionally tests metadata mapping, not plugin execution.

Expected: no menu item promises an action that cannot run.

### Task C3: Implement Plugin Menu Rendering And Navigation

**Files:**

- Modify: `plugins/nomux-app-shell/src/lib.rs`
- Add plugin-local tests if the crate supports `cargo test`
- Modify: `plugins/nomux-app-shell/README.md`

- [ ] Render one-row top menu.
- [ ] Render only categories with at least one enabled release action, except
      that debug builds may include disabled future categories for validation.
- [x] Add a non-shipped plugin preview renderer for release-projection fixture
      tests. This proves the plugin crate can consume conservative menu
      metadata, but it is not wired to runtime rendering or layouts.
- [ ] Implement keyboard navigation:
  - `Alt+S`, `Alt+P`, `Alt+T`, `Alt+L`, `Alt+C`, `Alt+H`,
  - left/right between categories,
  - up/down inside dropdown,
  - Enter activates,
  - Esc closes.
- [ ] Implement mouse navigation:
  - left click category opens dropdown,
  - left click item activates,
  - click outside behavior follows what Phase 3.5B proved.
- [ ] Render dropdowns within plugin pane or floating overlay according to Phase 3.5B result.
- [ ] If Phase 3.5B did not prove focus return and mouse delivery, do not
      implement this task yet. Continue with CLI fallback, session picker, and
      docs instead.
- [ ] Before enabling plugin rendering in any generated layout, record:
  - whether a true one-row top menu feels like app chrome rather than an extra
    terminal pane,
  - whether dropdowns can overlay panes cleanly or must be constrained to the
    plugin pane,
  - whether one plugin pane can manage both top and bottom, or top+bottom needs
    two plugin panes,
  - what happens to shell focus after Esc and after action dispatch,
  - what happens when the parent terminal is resized.

Expected: menu can be navigated without touching backend actions.

### Task C4: Add Tab Actions Conservatively

**Files:**

- Modify: `src/backend/mod.rs`
- Modify: `src/backend/zellij.rs`
- Modify: `src/control/actions.rs`
- Modify: `src/control/executor.rs`
- Modify: `src/cli.rs`
- Modify: `tests/control_executor.rs`
- Modify: `tests/cli_smoke.rs`

- [x] Add actions only where Zellij CLI support is clear:
  - new tab,
  - next tab,
  - previous tab,
  - rename tab,
  - close tab with confirmation.
- [x] Keep tab close confirmation distinct from pane close confirmation.
- [x] Do not add advanced tab movement until help/action docs are clear.

Expected: Tabs menu contains working entries, and every destructive tab action requires confirmation.

### Task C5: Define Plugin Dispatch Bridge And Release Projection

**Files:**

- Modify: `plugins/nomux-app-shell/src/lib.rs`
- Modify: `plugins/nomux-app-shell/README.md`
- Modify: `src/layouts.rs`
- Modify: `src/cli.rs`
- Modify: `tests/cli_smoke.rs`

- [x] Decide bridge based on Phase 3.5B:
  - direct Zellij plugin API for pure Zellij actions where safe,
  - `Run "nomux" ...`/command bridge for NoMux metadata/session actions,
  - no bridge for actions that require user confirmation until confirmation UI is implemented.
- [x] Add a small dispatch matrix before coding:
  - action label,
  - dispatch mechanism,
  - required permission,
  - whether confirmation/prompt is required,
  - expected failure message.
- [x] Treat Detach as a special case:
  - if Zellij plugin API exposes a reliable detach action, wire `Session -> Detach`;
  - if it does not, keep `F10 Detach` visible and make the menu item explain
    "Press F10 to detach" instead of pretending the click can detach.
- [x] Treat Close Pane and Close Tab as confirmation-only plugin actions until
      the plugin confirmation surface is implemented and manually validated.
- [x] Ensure action execution does not store command output.
- [x] Ensure failures show short visible messages in plugin UI.
- [x] Do not wire user-defined commands through the plugin bridge until Phase
      3.5F config validation and confirmation metadata exist.
- [x] Add `nomux action menu --json --plugin-release` so future plugin work can
      consume a conservative release projection:
  - enabled only for internal plugin help,
  - hint-only for CLI/keybinding fallbacks such as `Run: nomux`,
    `Press F10 to detach`, and `nomux action split-right`,
  - confirmation-required for close actions,
  - prompt-required for rename actions,
  - unsupported for user-defined commands and saved prompts until runtime
    confirmation/prompt UI is validated.
- [ ] Implement the actual plugin runtime dispatch bridge only after Phase
      3.5B records attached-terminal proof for keyboard activation, mouse
      delivery, focus return, resize behavior, and acceptable placement.

Exit gate for Phase 3.5C: a user can discover and run core pane/layout/help actions from the top menu with keyboard or mouse. Current state: shared metadata, dispatch matrix, and release projection are ready; the runtime top-menu exit gate remains gated by Phase 3.5B attached-terminal validation.

---

## Phase 3.5D: Bottom Status Strip

**Goal:** Provide useful orientation and shortcut recovery without wasting space.

### Task D1: Define Status Model

**Files:**

- Create: `src/control/status.rs`
- Modify: `src/control/mod.rs`
- Create: `tests/control_status.rs`

- [x] Add `StatusContext`:
  - workspace/session display name,
  - tab label/index when known,
  - mouse configured state,
  - pane count only when reliable,
  - fallback hints.
- [x] Add tests for wide, 80-column, and narrow output.
- [x] Required narrow content:

```text
[Alt] Menu  [F1/?] Help  [F10] Detach
```

Expected: status rendering is deterministic and width-bounded.

### Task D2: Integrate Status Into Fallback Bar

**Files:**

- Modify: `src/control/render.rs`
- Modify: `src/cli.rs`
- Modify: `tests/control_executor.rs`
- Modify: `tests/cli_smoke.rs`

- [x] Reuse `StatusContext` for `nomux action bar`.
- [x] Keep fallback status and plugin status consistent in wording.
- [x] Do not show pane count unless it comes from reliable metadata or plugin state.

Expected: fallback bar and planned plugin status speak the same language.

### Task D3: Add Plugin Bottom Status Or Top-Only Mode

**Files:**

- Modify: `plugins/nomux-app-shell/src/lib.rs`
- Modify: `src/layouts.rs`
- Modify: `tests/layout_resolution.rs`
- Modify: `scripts/manual/plugin_layout_probe.sh`

- [ ] If Phase 3.5B proved two plugin panes work cleanly, add a bottom status plugin pane.
- [ ] If two plugin panes steal focus or waste space, implement top-only mode and keep status on the top row.
- [ ] Add config/layout switch for:
  - plugin top only,
  - plugin top plus bottom,
  - static fallback.
- [ ] Do not show plugin bottom action chips as clickable until the plugin
      proves it receives mouse events in the bottom region and focus returns to
      the active shell after interaction.
- [ ] For small terminals, prefer top-only status over permanent extra rows if
      the bottom strip materially reduces usable pane space.

Exit gate for Phase 3.5D: status improves orientation, and small terminals can preserve pane space.

---

## Phase 3.5E: Session Picker MVP

**Goal:** Make reconnect/switch visible from startup and from the app-shell menu.

### Task E1: Extract Session Picker Data Model

**Files:**

- Modify: `src/commands/workspace.rs`
- Create: `src/control/session_picker.rs`
- Modify: `src/control/mod.rs`
- Create: `tests/session_picker.rs`
- Modify: `tests/cli_smoke.rs`

- [x] Build `SessionPickerRow` from existing `WorkspaceSummary`.
- [x] Include:
  - display name,
  - project path,
  - state: attached/running/exited/stale/unmanaged/unknown as currently knowable,
  - last-used only if metadata is reliable; otherwise omit or show `unknown`.
- [x] Do not display `attached` unless backend output or plugin/client events
      prove that state. Current Zellij CLI parsing may only prove "running" or
      "exited".
- [x] If "last used" is desired, first add reliable timestamp updates:
  - update metadata on create,
  - update metadata on attach,
  - update metadata when NoMux runs a workspace action,
  - test timestamp updates without relying on wall-clock sleeps.
      Otherwise, omit the column or show `unknown`.
- [x] Sorting:
  1. clear current-project detached/running matches,
  2. running/attached known NoMux sessions,
  3. exited/resurrectable,
  4. stale metadata,
  5. unmanaged backend sessions.
- [x] Tests cover sorting and visible uncertainty.

Expected: picker model is testable without a terminal.

### Task E2: Improve Startup Lobby Rendering

**Files:**

- Modify: `src/cli.rs`
- Modify: `tests/cli_smoke.rs`

- [x] Use the session picker model in `nomux` default output.
- [x] Keep `nomux sessions` plain tabular for scripts.
- [x] Show concise footer:

```text
[Enter] Attach   [N] New   [K] Kill...   [D] Doctor   [F1/?] Help
```

for interactive mode only. In non-interactive tests/output, keep commands explicit:

```text
Attach: nomux attach <name>
New: nomux new [name]
Help: nomux help
```

Current implementation: default non-interactive lobby uses the shared
`SessionPickerTable`, shows project paths when known, sorts current-project
matches first within the same state, and keeps explicit attach/recovery
commands. The shared picker footer now has an interactive key-hint mode and a
non-interactive command mode. Full interactive key handling remains future
work for the plugin/app-shell picker surface.

Expected: startup is more user-facing while scriptable sessions output remains plain.

### Task E3: Add Session Picker Menu Entry

**Files:**

- Modify: `src/control/menu.rs`
- Modify: `plugins/nomux-app-shell/src/lib.rs`
- Modify: `tests/control_menu.rs`

- [x] Verify the shared menu model contains `Session -> Attach / Switch...`
      mapped to `MenuAction::SessionLobby`; add it if missing.
- [x] Add tests that `Attach / Switch...` is visible in the Session menu and
      has a keyboard/palette recovery path.
- [x] In plugin mode, do not claim this opens a picker until Task E4 has a
      data path and rendered surface. Before E4, the plugin may show a short
      command hint such as `Run: nomux`.
- [x] In fallback mode, make Help/palette show `nomux` and
      `nomux attach <name>` commands.

Expected: users can find reconnect from inside a session.

### Task E4: Implement Plugin Session Picker Surface

**Files:**

- Modify: `plugins/nomux-app-shell/src/lib.rs`
- Modify: `plugins/nomux-app-shell/README.md`
- Modify: `scripts/manual/plugin_mouse_probe.md`

- [x] Add a structured machine-readable session command before plugin parsing:

```bash
nomux sessions --json
```

- [x] JSON rows must include only reliable fields:
  - display name,
  - backend session name,
  - project path when known,
  - state as currently knowable,
  - pane summary from metadata,
  - layout name from metadata.
- [x] Do not include `attached` or `last_used` in JSON unless the same reliable
      metadata/backend evidence exists for CLI rendering.
- [x] Structured session JSON prerequisite is complete and covered by
      `sessions_json_*` CLI tests.
- [x] Add reliable last-used metadata and include `last_used_at` in
      `nomux sessions --json` when known.
- [x] Render session picker rows from `nomux sessions --json` or another
      structured data path. Do not parse human table output.
- [x] Click/Enter on row attaches or switches for running/exited rows via direct
      Zellij session switching.
- [x] Kill/cleanup remains visible as a recovery command instead of being run
      destructively without a separate confirmation flow.
- [x] Stale/unknown rows remain visible with recovery actions.
- [x] If the plugin cannot run/read structured NoMux command output without
      overbroad permissions, leave the menu entry as a command hint and keep the
      startup lobby as the MVP.
- [x] If runtime session switching from a plugin is not reliable, keep
      `Session -> Attach / Switch...` as a visible hint to run `nomux` and
      document startup lobby reconnect as the supported MVP.

Expected: reconnect is one selection from menu, not a remembered command.

Exit gate for Phase 3.5E: a returning user can see existing sessions and reconnect from startup or the Session menu. Current state: startup lobby, structured session JSON, reliable `last_used_at`, and plugin session picker code are complete; live mouse/focus/switch behavior remains gated by attached-terminal validation.

---

## Phase 3.5F: User-Defined Menu Entries

**Goal:** Let users expose saved commands and later saved prompts in the menu without editing Zellij config.

**Defer until:** Phase 3.5C and 3.5E are working. Exception: F1/F2
CLI/shared-menu metadata work may proceed while plugin rendering is gated,
because it improves the future menu model without claiming runtime clickability.

### Task F1: Extend Config Schema For Menu Entries

**Files:**

- Modify: `src/config.rs`
- Modify: `tests/config_state.rs`
- Add fixture files under `tests/fixtures/config/`

- [x] Add config shape:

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

- [x] Validate:
  - label non-empty,
  - menu is one of supported menus,
  - command non-empty,
  - `confirm` defaults to `true` unless explicitly set to `false`,
  - `danger = "destructive"` entries require `confirm = true`,
  - NoMux does not try to infer danger from command text in the MVP.

Expected: invalid config fails with actionable errors.

### Task F2: Render User Entries In Commands Menu

**Files:**

- Modify: `src/control/menu.rs`
- Modify: `tests/control_menu.rs`
- Modify: `plugins/nomux-app-shell/src/lib.rs` only after plugin menu rendering
  is ungated

- [x] Show user entries under `Commands`.
- [x] Keep built-in actions above user entries.
- [x] Mark confirmation-required entries visually.
- [x] Do not run user entries on hover/open.
- [x] Keep `default_menu_bar()` as the built-in-only model for callers that do
      not have config loaded.
- [x] Add a config-aware constructor such as
      `menu_bar_with_user_entries(entries: &[MenuEntry])`.
- [x] Give user entries explicit menu metadata:
  - visible label exactly as configured,
  - command string kept as data,
  - confirmation flag kept as data,
  - `danger = destructive` mapped to destructive metadata,
  - safe-but-confirmed entries mapped to caution/confirmation metadata.
- [x] Do not execute configured commands from shared menu construction.
- [x] Do not parse or infer command danger from shell text.
- [x] Add tests that:
  - built-in `Saved Commands` remains above configured entries,
  - non-confirmed safe entries are visible and marked safe,
  - confirmed safe entries are visible and marked as requiring confirmation,
  - destructive entries require confirmation and are marked destructive,
  - user entries do not weaken the existing requirement that menu items have a
    shortcut, palette path, explicit action, or disabled explanation.
- [x] If plugin rendering is still gated, stop after shared metadata/tests and
      record that runtime click/execute remains deferred.
- [x] Surface configured workflow entries in the keyboard-first palette as
      discoverable-only rows while plugin confirmation/runtime execution remains
      gated.
- [x] Document configured workflow entries in contextual CLI help so users can
      discover them without reading the README.

Expected: user entries are discoverable but not risky.

### Task F3: Add Saved Prompts As A Later Commands Subsection

**Files:**

- Modify: `src/config.rs`
- Modify: `src/control/menu.rs`
- Modify: `tests/config_state.rs`
- Modify: `tests/control_menu.rs`

- [x] Add saved prompts only after user command entries work.
- [x] Treat prompts as text templates, not auto-executed shell commands.
- [x] Require explicit command/target for any prompt that launches a process.
- [x] Add saved prompts to the plugin UI after the command-entry confirmation
      flow is implemented and tested.
- [x] Keep prompt labels and command labels visually distinct if both appear in
      `Commands`, so users can tell "insert/use text" from "run process".
- [x] Surface saved prompts in the keyboard-first palette as text-template rows
      without executing shell commands.
- [x] Document saved prompts in contextual CLI help as text templates, not shell
      commands.
- [x] Include saved prompts and configured workflow entries in
      `nomux action menu --json` so future app-shell/plugin work can consume the
      same Commands menu metadata.

Exit gate for Phase 3.5F: users can add their own common workflows as discoverable metadata while NoMux remains explicit and safe. Current state: config, shared menu, palette, help, JSON metadata, plugin Commands picker, confirmed user-command execution, and saved-prompt insertion code are complete; live focus/mouse behavior remains gated by attached-terminal validation.

---

## Cross-Phase Validation Matrix

Run these before declaring Phase 3.5 complete:

```bash
cargo fmt --check
cargo test
scripts/manual/preflight_validation.sh
scripts/manual/pty_small_terminal_smoke.py
scripts/manual/plugin_layout_probe.sh
scripts/manual/plugin_runtime_probe.sh --self-test
```

Additional code-level checks before a controller marks an autonomous package
complete:

- For CLI/shared-model work:

```bash
cargo fmt --check
cargo test --test control_menu
cargo test --test config_state
cargo test
git diff --check
```

- For plugin-code work:

```bash
cd plugins/nomux-app-shell
cargo test -- --nocapture
cargo build --target wasm32-wasip1
```

- For layout/fallback work:

```bash
cargo test --test layout_contract
cargo test --test layout_resolution
cargo test --test cli_smoke action_bar -- --nocapture
```

Manual human-attached validation:

- [ ] plugin top menu opens by mouse click,
- [ ] plugin top menu opens by keyboard,
- [ ] Esc returns to shell typing,
- [ ] F1 Help remains discoverable, and `?` Help works or is explicitly documented as unavailable in the current Zellij mode,
- [ ] F10 detach remains visible and works,
- [ ] mouse selection/copy behavior is documented and recoverable with F12,
- [ ] SSH session fallback is usable,
- [ ] nested mux fallback is usable,
- [ ] small terminal uses compact/top-only mode,
- [ ] full-screen apps such as `nvim` and `less` do not become unusable.

## Stop Conditions

Stop plugin implementation and keep static fallback as default if any of these remain true after Phase 3.5B:

- plugin focus cannot reliably return to shell typing,
- plugin click handling only works in a narrow set of terminals,
- top/bottom plugin placement wastes too much space or breaks ordinary pane use,
- install/build requires a complex toolchain that conflicts with NoMux one-command install goals.

If a stop condition is hit, keep Phase 3.5A, improve palette/session lobby, and defer clickable controls until Zellij/plugin support is cleaner.
