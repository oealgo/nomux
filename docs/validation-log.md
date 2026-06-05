# Validation Log

## Manual Validation Run Template

Use `scripts/manual/validation_report.sh` to generate this structure with
environment evidence filled in. Do not mark a manual validation item complete
until the run has been performed in the named environment and the result is
recorded as `Pass`, `Fail`, or `Blocked`.

- Result: Not run / Pass / Fail / Blocked
- Environment: OS, terminal, shell, dimensions, SSH/tmux/Zellij state
- Versions: NoMux commit, NoMux version, Zellij version
- Transcript: path or pasted command output
- Reproduction commands: exact commands and keys used
- Physical key bytes: output from `scripts/manual/function_key_probe.py`,
  plus where it was captured: outside NoMux, inside NoMux, SSH, tmux, or nested
  Zellij
- Confusion observed: user-visible ambiguity or surprise
- Release impact: none / blocks MVP / narrows supported scope
- Follow-up: issue, commit, or explicit no-action decision

## 2026-06-04 Tab Indicator And Manager

### Baseline

| Check | Command | Result |
| --- | --- | --- |
| Zellij tab JSON shape | `zellij action list-tabs --json` outside an attached client | Blocked: Zellij did not emit tab JSON; it asked for a session name and listed existing sessions, so selected non-current tab close-by-id must remain gated behind parser/attached validation |
| App-shell tab/status guardrails | `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml two_row_contract_ -- --nocapture`; `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_ -- --nocapture`; `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml menu_items_stay_visible_when_multiple_tabs_exist -- --nocapture` | Pass before tab-indicator changes: two-row contract `2` tests, tab filter `14` tests, menu visibility `1` test |
| Full baseline | `cargo fmt --check`; `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml`; `cargo test` | Pass before tab-indicator changes: plugin suite `59` tests, full Rust suite with `107` cli-smoke tests and all other test targets passing |

## 2026-06-04 Reliability And Discoverability Polish

### Baseline

| Command | Output |
| --- | --- |
| `git status --short` | no output |
| `git log --oneline -5` | `384fa50 docs: harden reliability polish plan`; `9b32d4e docs: plan reliability discoverability polish`; `c654c70 fix: split from app shell near terminal pane`; `c8d771d fix: split panes near focused terminal`; `3b4bed4 fix: skip backend-only rows in workspace bulk kill` |
| `nomux --version` | `nomux 0.1.16` |
| `zellij --version` | `zellij 0.44.3` |
| `nomux doctor` | Zellij found; config missing/defaults used; app-shell mode auto with plugin artifact found at `/home/os/.local/share/nomux/plugins/nomux_app_shell.wasm`; mouse auto; metadata ok with 14 workspace files; terminal warnings for dumb/no-color |
| baseline automated tests | Pass: app-shell filters `tab`, `split`, `status_row`, `menu_items`; layout-resolution filters `app_shell`, `quick_layouts`; cli-smoke filters `workspaces_`, `layout_action_` |

### Live E2E Sessions

| Case | Workspace | Command | Result | Cleanup |
| --- | --- | --- | --- | --- |
| Render probe | `nomux-e2e-render-1780531724` | `scripts/manual/app_shell_e2e_probe.py --case render --session nomux-e2e-render-1780531724` | Pass: app-shell plugin pane detected | Pass: `nomux sessions \| rg 'nomux-e2e-render'` returned no rows |
| First click | `nomux-e2e-first-click-1780531810` | Attached with `nomux attach`, sent SGR mouse click at `Split >` twice through PTY | Pass: first click focused `nomux-app-shell` with one terminal pane; second click dispatched split and showed `Split right: focused terminal -> new pane.` | Pass: `nomux kill nomux-e2e-first-click-1780531810 --yes`; no session row remained |
| Split geometry | `nomux-e2e-split-1780531800` | `scripts/manual/app_shell_e2e_probe.py --case split-geometry --session nomux-e2e-split-1780531800` plus attached PTY and Zellij CLI split | Pass: before split one terminal pane at `x=0,y=2,cols=80,rows=22`; after split terminal panes at `x=0,y=2,cols=40,rows=22` and `x=40,y=2,cols=40,rows=22`; app-shell plugin stayed at `x=0,y=0,cols=80,rows=2` | Pass: probe cleanup removed workspace; no session row remained |

### Phase 2 Workspace Manager

| Check | Command | Result |
| --- | --- | --- |
| Grouped rows | `cargo test --test cli_smoke workspaces_manager_groups_running_recent_stale_and_unmanaged_rows -- --nocapture` | Red before grouping, pass after `Running`, `Recent / exited`, and `Recovery` headings were added |
| Cleanup refresh | `cargo test --test cli_smoke workspaces_interactive_cleanup_stale_refreshes_manager -- --nocapture` | Pass: cleanup already redrew the manager; regression test retained |
| Selected kill | `cargo test --test cli_smoke workspaces_interactive_k_kills_selected_workspace_after_confirmation -- --nocapture` | Red before selected-row state because `1` switched immediately; pass after number-select plus `K` kill |
| Workspace suite | `cargo test --test cli_smoke workspaces_ -- --nocapture` | Pass: 11 tests |

### Phase 3 Two-Row Tabs

| Check | Command | Result |
| --- | --- | --- |
| Plugin two-row contract | `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml two_row_contract_ -- --nocapture` | Pass: single tab has no `Tabs:`, multiple tabs show inline numbered tabs and keep row 3 empty |
| Long tab labels | `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_strip_keeps_numbers_readable_for_long_names -- --nocapture` | Pass |
| Layout two-row contract | `cargo test --test layout_resolution plugin_app_shell_layouts_keep_exactly_two_rows -- --nocapture` | Pass |
| Tab suite | `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab -- --nocapture` | Pass: 19 tests |
| Installed plugin hash | `sha256sum /home/os/.local/share/nomux/plugins/nomux_app_shell.wasm` | `568dcd025a983623012b8773997d0c54cc259803c6b09dd459302c2bae4e8e99` |
| Live tabs | `nomux new --detach nomux-e2e-tabs-1780532645`; attached with `nomux attach`; ran `nomux action --workspace nomux-e2e-tabs-1780532645 new-tab` inside the attached shell | Pass: one-tab state showed two app-shell rows and no `Tabs:` prefix; two-tab state showed `Tabs: 1 Tab #1  [2 Tab #2]` on row 2 while row 1 still showed `NoMux Session Pane Tabs Layout Commands Help`; geometry showed `nomux-app-shell` panes at `rows=2` in both tabs |
| Cleanup | `nomux kill nomux-e2e-tabs-1780532645 --yes`; `nomux sessions \| rg nomux-e2e-tabs` | Pass: workspace removed |

### Phase 4 Installation Clarity

| Check | Command | Result |
| --- | --- | --- |
| README install lead | `cargo test --test manual_validation_scripts readme_leads_with_one_command_install_without_cargo_requirement -- --nocapture` | Pass |
| Installer completion text | `cargo test --test manual_validation_scripts install_script_dry_run_documents_one_command_install_path -- --nocapture` | Red before installer printed `NoMux installed.` and `No Rust/Cargo knowledge is needed for normal use.`; pass after update |
| Install/readme script filters | `cargo test --test manual_validation_scripts install_script_ -- --nocapture`; `cargo test --test manual_validation_scripts readme_documents_one_command_release_and_local_install -- --nocapture` | Pass |

### Phase 5 Demo Workspace

| Check | Command | Result |
| --- | --- | --- |
| Demo command smoke | `cargo test --test cli_smoke demo_command_starts_named_demo_workspace_detached -- --nocapture` | Red before `demo` existed; pass after `nomux demo --detach` created the `demo` workspace and materialized `layouts/demo.kdl` |
| Demo/layout filters | `cargo test --test cli_smoke demo_ -- --nocapture`; `cargo test --test cli_smoke layout_list_and_preview_are_discoverable -- --nocapture`; `cargo test --test layout_resolution workflow_layouts_are_materialized_into_nomux_home -- --nocapture` | Pass |

### Review Follow-Up

| Check | Command | Result |
| --- | --- | --- |
| Workspace manager selected-row clamp | `cargo test --test cli_smoke workspaces_interactive_keeps_selection_visible_after_killing_last_selected_row -- --nocapture` | Red before the selected marker disappeared after killing the last selected row; pass after the rendered selection clamps to the remaining row |
| Contextual demo help | `cargo test --test cli_smoke contextual_help_exposes_demo_workspace -- --nocapture` | Red before `nomux help demo` existed; pass after the help topic lists `nomux demo`, `nomux demo --detach`, and `nomux attach demo` |
| Focused review filters | `cargo test --test cli_smoke contextual_help_ -- --nocapture`; `cargo test --test cli_smoke workspaces_ -- --nocapture` | Pass: contextual help filter `5` tests; workspace manager filter `11` tests |

### Final Verification

- CLI build: Pass via `cargo install --path . --force`
- Plugin build: Pass via `cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release`
- Installed binary: `/home/os/.cargo/bin/nomux`, hash `de059c0d0c40ae05107cfe2a0f7f58fed5868588f24fcc760061cdcbf0713619`
- Installed plugin: `/home/os/.local/share/nomux/plugins/nomux_app_shell.wasm`, hash `568dcd025a983623012b8773997d0c54cc259803c6b09dd459302c2bae4e8e99`
- Phase 1 installed plugin hash: `da12ee6012cc59b9b642eb8e88e74c3d998fbac8f29c9477d4c8699be36eb87f`
- `nomux doctor` after install: Pass; Zellij `0.44.3` found; app-shell mode `auto`; plugin artifact found; new sessions use clickable app shell; metadata ok; only terminal warnings were from the non-interactive `TERM=dumb` environment.
- Full verification command: Pass for `cargo fmt --check`, plugin tests (`59 passed`), full Rust tests (`107 cli_smoke`, `42 manual_validation_scripts`, and all other test targets passed), plugin release build, CLI install, plugin copy, and `nomux doctor`.
- Final render probe: Pass with `scripts/manual/app_shell_e2e_probe.py --case render --session nomux-e2e-final-render-1780533094`; app-shell plugin pane detected and cleanup completed.
- Final demo smoke: Pass with `nomux demo --detach`; created `demo`, metadata reported `4` panes (`shell`, `demo notes`, `sample log`, `actions`), then `nomux kill demo --yes` removed it.
- Final workspace-manager live check: Pass with temporary `nomux-e2e-final-workspaces-1780533146`; attached client showed two-row app shell, `zellij action new-pane --floating --close-on-exit -- nomux workspaces --current ...` opened a floating manager pane, live geometry kept `nomux-app-shell` at `pane_y=0`, `pane_rows=2`, and cleanup removed the workspace.
- Screenshot asset: unchanged; no clean controlled terminal image capture was available in this run, so `docs/assets/nomux-screenshot.svg` was left untouched.

## 2026-06-03 App Shell Tab/Status Row Regression

Result:

- Overall: Pass for automated plugin coverage and bounded installed-workspace
  smoke.
- Release impact: fixes the multi-tab app shell regression where the tab strip
  replaced the second visible menu/status row in the default two-row plugin
  pane.
- Contract: row 1 is the menu bar. Row 2 is always the visible
  detail/status/action row. When more than one tab exists, compact tabs render
  inline on row 2 with the common actions; no separate third row is required.

Commands:

```bash
cargo fmt --check
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo test
cargo build --release
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
cargo install --path . --force
install -m 644 plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm /home/os/.local/share/nomux/plugins/nomux_app_shell.wasm
nomux doctor
nomux new --layout dev --detach codex-tab-row-probe-1780523128
nomux sessions | rg "codex-tab-row-probe-1780523128|running"
nomux kill codex-tab-row-probe-1780523128 --yes
```

Evidence:

- Plugin tests cover single-tab no-tab-strip rendering, multi-tab inline tabs
  with `Menu Alt+M`, `Leave F10`, `+ Tab`, `Split >`, and `Split v`, and mouse
  hotspots for both tab switching and action clicks on the same visible row.
- Installed plugin artifact hash after the fix:
  `7a0cbbcb7dffa76b19aaf4e837212021d7d44035a7fb36a3a8b5be1a2f34d6cf`.
- The installed CLI created and killed
  `codex-tab-row-probe-1780523128`; generated layouts point at
  `/home/os/.local/share/nomux/plugins/nomux_app_shell.wasm` with
  `size=2`.

## 2026-06-04 Workspace Manager Kill/Refresh Regression

Result:

- Overall: Pass for automated workspace-manager regression coverage.
- Release impact: fixes `Kill all except current` when backend-only NoMux
  sessions are visible before metadata-backed workspaces, and verifies the
  interactive manager redraws after the bulk action.
- Root cause: `kill-others` built targets from the full visible session report,
  including backend-only `exited` rows with no NoMux metadata file. The
  metadata-backed kill path then failed with `workspace <backend-id> not found`
  before reaching real managed workspaces.

Commands:

```bash
cargo test --test cli_smoke workspaces_ -- --nocapture
cargo fmt --check
cargo test
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
```

Evidence:

- Added a direct regression where `nomux workspaces kill-others --current keep
  --yes` skips backend-only rows and still kills metadata-backed workspace
  `old`.
- Added an interactive regression where `A`, `y` kills the other workspace and
  the manager immediately redraws without showing `old  running`.
- Backend-only rows are reported as skipped instead of aborting the whole bulk
  action.

## 2026-06-04 App Shell Split Placement Regression

Result:

- Overall: Pass for automated command-shape coverage and attached Zellij
  geometry smoke.
- Release impact: fixes `Split right` / `Split down` from the app-shell menu
  creating tiny panes in the top shell/action area instead of splitting the
  remembered terminal pane.
- Root cause: the plugin bridge focused the remembered terminal pane, then ran
  `zellij action new-pane --direction <direction>` without
  `--near-current-pane`. In a plugin/menu-originated action, Zellij could place
  the new pane according to client/layout context rather than next to the
  terminal pane the user intended.

Commands:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml split_bridge_command_splits_even_if_terminal_is_already_focused -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo test
cargo build --release
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
cargo install --path . --force
install -m 644 plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm /home/os/.local/share/nomux/plugins/nomux_app_shell.wasm
```

Attached smoke evidence:

- Started a temporary attached workspace
  `split-attached-probe-1780528142` in a PTY.
- Queried live geometry with
  `zellij --session <backend> action list-panes --json --geometry --state --tab --all`.
- Ran the fixed split command:
  `zellij action focus-pane-id terminal_0 && zellij action new-pane --near-current-pane --direction right`.
- Before: shell pane geometry was `(x=0, y=0, columns=80, rows=22)`.
- After: two main terminal panes were `(x=0, y=0, columns=40, rows=22)`
  and `(x=40, y=0, columns=40, rows=22)`.
- Temporary workspace was killed after the smoke.

## 2026-06-03 Workspace Manager Pane

Result:

- Overall: Pass for automated CLI manager behavior and plugin dispatch tests.
- Release impact: replaces the cramped in-plugin Session picker as the default
  session-management path. `Session -> Workspaces...` now opens a large
  floating pane running `nomux workspaces`.
- Remaining: live attached validation should confirm the floating pane size,
  focus return, mouse clicks, close behavior, and switch-session behavior in the
  user's terminal.

Commands:

```bash
cargo test --test cli_smoke workspaces_ -- --nocapture
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
```

Evidence:

- `nomux workspaces --current <name>` renders running/recent/stale/unmanaged
  rows with the current workspace marked and visible actions for switch, new,
  kill selected, kill all except current, cleanup stale, refresh, and close.
- `nomux workspaces kill-others --current <name> --yes` kills only
  running/exited NoMux workspaces other than the current one.
- `nomux workspaces cleanup-stale --yes` removes stale metadata without
  touching running workspaces.
- The app-shell Session menu opens `zellij action new-pane --floating
  --close-on-exit -- nomux workspaces --current <workspace>` instead of
  squeezing workspace management into the top plugin rows.

Follow-up fixes:

- `nomux workspaces --interactive` now supports in-manager confirmation for
  `A` kill-all-except-current, `C` cleanup-stale, and `K` kill-selected instead
  of only printing shell commands.
- The app-shell plugin opens the workspace manager with `--close-on-exit`, so
  pressing `Q` in the manager closes the floating pane.
- New generated plugin layouts reserve two top rows instead of three, avoiding
  an empty tab row when only one tab exists. Existing already-running sessions
  keep their generated layout until restarted.

## 2026-06-02 Phase 3.5A Static Bar Polish

Result:

- Overall: Pass for automated coverage and bounded local smoke checks.
- Release impact: improves the default generated layouts by replacing the
  8-row one-shot help pane with a 2-row watched action/status pane.

Environment:

- OS environment: Linux non-interactive test run
- Terminal width evidence: `COLUMNS` and explicit-width CLI checks
- NoMux version: `0.1.14`

Commands:

```bash
cargo test
cargo test --test cli_smoke action_bar -- --nocapture
for width in 120 80 42 24 10; do COLUMNS=$width target/debug/nomux action bar; done
timeout 2s target/debug/nomux action bar --watch --width 80
```

Observed:

- Wide and 80-column bars render as two rows with `[Alt] Menu`,
  `[F1/?] Help`, split controls, close/focus/zoom, layouts, mouse, and
  `[F10] Detach`.
- Narrow bars degrade to `[F1] Help  [F10] Detach`, then `F1 F10`.
- Generated built-in and quick layouts now use `nomux action bar --watch`,
  `size=2`, and no hardcoded `--width 80`.
- Watch mode redraws the pane and uses live terminal width when stdout exposes
  it, falling back to `COLUMNS` and then 80.
- Pane count is intentionally omitted from the rendered fallback bar because
  the generated value is not live after splits/closes.

## 2026-06-02 Phase 3.5B Plugin Feasibility Start

Result:

- Overall: Pass for B1 layout probe, B2 local WASM build, and code-side B3
  typed event handling.
- Remaining: Blocked for B3 human-attached input/focus validation in this
  Codex process because `ZELLIJ_SESSION_NAME` is not set.
- Release impact: plugin mode remains non-default; static fallback remains the
  shippable one-command path.

Environment:

- Zellij: 0.43.1
- Rust: 1.96.0 stable
- WASM target: `wasm32-wasip1`
- Plugin API crate: `zellij-tile` 0.44.3

Commands:

```bash
cargo test --test manual_validation_scripts plugin -- --nocapture
scripts/manual/plugin_layout_probe.sh --timeout 3 --session nomux-plugin-probe-test-2
cd plugins/nomux-app-shell
rustup target add wasm32-wasip1
cargo build --target wasm32-wasip1
```

Observed:

- `layouts/app-shell-probe.kdl` starts a bounded Zellij session with built-in
  top `zellij:tab-bar`, normal terminal panes, and bottom `zellij:status-bar`.
- `scripts/manual/plugin_layout_probe.sh` launches through `script(1)` and
  deletes the throwaway session after timeout.
- `plugins/nomux-app-shell` builds
  `target/wasm32-wasip1/debug/nomux_app_shell.wasm`.
- The plugin subscribes to key and mouse events and has explicit idle, menu,
  help, and confirmation states.
- `scripts/manual/plugin_mouse_probe.md` records the required real-terminal
  observations for click, `Alt+H`/`F1`, arrows, Enter, Esc, typing after Esc,
  focus return, and resize.
- `scripts/manual/plugin_layout_probe.sh --placement <name>` supports
  `top-bottom`, `top-only`, `bottom-only`, and `floating`; each variant was
  launched under a bounded timeout and cleaned up.

Remaining limitation:

- Real mouse delivery, dropdown focus return, and resize rendering still need
  a human-attached Zellij terminal. Do not enable plugin mode by default until
  that checklist passes and packaging is solved.

## 2026-06-02 Phase 3.5 Plan Readiness Review

Result:

- Overall: Pass for plan-readiness documentation; superseded in part by later
  F2/F3 shared metadata implementation and the shared menu JSON export below.
- Release impact: no product behavior change; reduces autonomous-worker risk by
  clarifying current implementation state, plugin gates, and the next safe
  non-plugin task.

Observed:

- The implementation plan is detailed enough for autonomous package execution.
- Plugin menu/status/session-picker implementation remains correctly gated on
  real attached-terminal evidence for mouse delivery, focus return, resize
  rendering, dropdown placement, and top/bottom plugin placement.
- The plan originally recorded Phase 3.5F F1 as implemented and F2
  shared-menu rendering as the next safe autonomous task. Later entries below
  close F2/F3 shared metadata; plugin runtime execution remains gated.
- A historical `StatusContext` note was clarified so future workers use the
  implemented shared status model instead of treating the older sequencing note
  as a current restriction.
- F2 now has a concrete checklist for config-aware menu construction,
  confirmation/destructive metadata, non-execution on menu open/hover, and test
  expectations.

Remaining limitation:

- This review does not close any human-attached plugin validation items.

## 2026-06-02 Shared Menu Metadata JSON Export

Result:

- Overall: Pass for CLI/shared-model coverage.
- Release impact: gives future app-shell/plugin work a tested config-aware menu
  snapshot without making the optional Zellij plugin crate depend on the full
  CLI crate.

Command:

```bash
cargo test --test cli_smoke action_menu_json_exports_shared_config_aware_menu_model -- --nocapture
```

Observed:

- `nomux action menu --json` exports the shared menu categories in product
  order: `Session`, `Pane`, `Tabs`, `Layout`, `Commands`, `Help`.
- The JSON includes built-in menu actions plus configured `[[menu_entries]]`
  and `[[saved_prompts]]` metadata.
- Configured command rows preserve their command text, confirmation flag, and
  danger level. Saved prompt rows preserve prompt text as metadata only.
- This command does not require an attached Zellij client and does not execute
  configured commands or saved prompts.
- The older C1 warning about unwired shared-model `Tabs` entries is superseded:
  tab actions are now wired and tested in the CLI menu model. Plugin release
  rendering must still hide or disable anything its runtime bridge cannot
  dispatch.

Remaining limitation:

- This does not validate plugin click handling, dropdown placement, focus
  return, resize behavior, or top/bottom plugin pane placement in a real
  attached terminal.

## 2026-06-02 Plugin Runtime Probe Helper

Result:

- Overall: Pass for automated helper self-test and dry-run coverage.
- Release impact: makes Phase 3.5B attached-terminal validation easier to run
  repeatably, but does not close the human-observation gate.

Commands:

```bash
cargo test --test manual_validation_scripts plugin_runtime_probe -- --nocapture
scripts/manual/plugin_runtime_probe.sh --dry-run
```

Observed:

- The helper documents that it must be run from a real attached Zellij client
  for runtime validation.
- Dry-run output prints the exact build command, artifact path, and
  `zellij action start-or-reload-plugin file:...` launch command.
- Normal mode builds the `wasm32-wasip1` plugin artifact unless `--skip-build`
  is passed.
- Outside an attached Zellij client, the helper refuses to claim validation and
  directs the tester to `scripts/manual/plugin_mouse_probe.md`.
- `scripts/manual/preflight_validation.sh --self-test` now includes the helper
  self-test only, not the real attached launch.

Remaining limitation:

- Real plugin mouse delivery, keyboard activation, focus return, resize
  rendering, and placement acceptability still require a human-attached terminal
  run.

## 2026-06-02 Plugin Release Menu Projection

Result:

- Overall: Pass for CLI/shared-model coverage.
- Release impact: future plugin rendering can consume a conservative menu
  projection without advertising unvalidated click behavior.

Command:

```bash
cargo test --test cli_smoke action_menu_json_plugin_release_projection_never_advertises_unvalidated_clicks -- --nocapture
```

Observed:

- `nomux action menu --json --plugin-release` exports the same shared menu model
  with a `plugin_release` object on each menu item.
- Internal Help is the only enabled plugin item in the current conservative
  projection.
- Session attach/switch, detach, split, layout, and command-picker items are
  represented as fallback hints such as `Run: nomux`, `Press F10 to detach`, or
  exact `nomux action ...` commands.
- Close actions are marked `confirmation_required`; rename actions are marked
  `prompt_required`.
- Configured workflow commands and saved prompts are marked
  `unsupported_for_plugin` until runtime confirmation/prompt UI is implemented
  and validated.

Remaining limitation:

- This is a metadata projection only. It does not implement or validate the
  plugin runtime dispatch bridge.

## 2026-06-02 Plugin Projection Fixture Preview

Result:

- Overall: Pass for plugin-crate fixture parsing and non-shipped preview
  rendering.
- Release impact: gives future plugin rendering code a tested conservative
  projection contract without adding runtime JSON parsing or coupling the plugin
  crate to the full CLI crate.

Command:

```bash
cd plugins/nomux-app-shell
cargo test -- --nocapture
```

Observed:

- `fixtures/menu-plugin-release.json` covers representative
  `plugin_release.availability` states: `enabled`, `hint_only`,
  `confirmation_required`, `prompt_required`, and `unsupported_for_plugin`.
- Test-only parsing uses `serde_json` as a dev dependency.
- The preview renderer hides `unsupported_for_plugin` items, renders fallback
  hints for hint-only rows, and renders gated confirmation/prompt text for
  unvalidated destructive or prompted rows.
- The preview output is width-bounded with the same `fit_line` helper used by
  plugin rendering.

Remaining limitation:

- This is not wired to runtime plugin rendering, generated layouts, mouse
  handlers, or dispatch. Those remain gated by real attached-terminal
  validation.

## 2026-06-02 Attached Plugin Runtime Probe Attempt From Codex

Result:

- Overall: Blocked for attached-terminal runtime validation in this Codex
  process.
- Release impact: confirms the helper builds the plugin artifact and refuses to
  claim runtime validation outside an attached Zellij client.

Environment:

- Terminal evidence: `TERM=dumb`
- Zellij client evidence: no `ZELLIJ` or `ZELLIJ_SESSION_NAME` environment
  variable present.

Command:

```bash
scripts/manual/plugin_runtime_probe.sh
```

Observed:

- `rustup target add wasm32-wasip1` reported the target up to date.
- The plugin crate built successfully for `wasm32-wasip1`.
- The helper printed the exact launch command:
  `zellij action start-or-reload-plugin file:plugins/nomux-app-shell/target/wasm32-wasip1/debug/nomux_app_shell.wasm`.
- The helper exited with code `1` and the explicit message:
  `BLOCKED: not inside an attached Zellij client.`

Remaining validation:

- Run `scripts/manual/plugin_runtime_probe.sh --skip-build` from a real
  attached Zellij terminal.
- Complete `scripts/manual/plugin_mouse_probe.md`, including mouse delivery,
  keyboard activation, focus return, resize behavior, floating-pane behavior,
  and placement acceptability.

## 2026-06-02 Default Fallback App-Menu Strip

Result:

- Overall: Pass for automated renderer, CLI, layout-template, and screenshot
  checks.
- Release impact: makes the shipped default UI closer to the intended app-shell
  mission without enabling the still-unvalidated clickable plugin.

Commands:

```bash
cargo test --test control_executor action_bar_shortens_to_fit_width_and_ascii_mode -- --nocapture
cargo test --test cli_smoke action_bar -- --nocapture
cargo test --test cli_smoke screenshot_asset_uses_current_visible_control_labels -- --nocapture
cargo test --test layout_contract
cargo test --test layout_resolution quick_layouts_are_materialized_into_nomux_home -- --nocapture
cargo run --quiet -- action bar --width 180
cargo run --quiet -- action bar --width 80
```

Observed:

- At wide widths, `nomux action bar` now renders:

```text
NoMux  Session | Pane | Tabs | Layout | Commands | Help  nomux = attach/switch  nomux new = new workspace
[F10] Detach  [F1/?] Help  [F2] New  [F3] Split→  [F4] Split↓  [F6] Close…  [F5] Rename  [F7] Focus  [F8] Zoom  [F9] Layouts
```

- At 80 columns it keeps the menu groups and the most important direct actions:

```text
NoMux  Session | Pane | Tabs | Layout | Commands | Help
[F10] Detach  [F1/?] Help  [F2] New  [F3] Split→  [F4] Split↓
```

- The no-`nomux` fallback embedded in built-in and quick layouts uses the same
  menu-strip vocabulary.
- The README and screenshot asset now show the menu-strip default and explicit
  `nomux new = new workspace` path.

Remaining limitation:

- The menu strip is still keyboard/command discoverability, not a clickable
  plugin menu. Clickable top menu/dropdowns remain gated by real attached
  Zellij validation.

## 2026-06-02 Default-Width Action Bar Discoverability

Result:

- Overall: Pass for automated renderer/CLI coverage.
- Release impact: improves discoverability for real terminal validation by
  keeping every advertised default F-key operation visible at 80 columns.

Environment:

- OS environment: Linux non-interactive test run
- NoMux commit before change: `fd830b9`
- NoMux version: `0.1.0`

Commands:

```bash
cargo test --test cli_smoke action_bar_renders_discoverable_actions
target/debug/nomux action bar --width 80
target/debug/nomux action bar --width 80 --ascii
```

Observed:

- The pre-change 80-column bar rendered `F2`, `F3`, `F7`, `F8`, `F6`,
  `F10`, and `Help`, but omitted `F4` split down and `F5` rename.
- The renderer now uses a compact `NoMux:` header for the priority fallback,
  allowing the 80-column Unicode and ASCII bars to show:
  `F2 New`, `F3 R`, `F4 D`, `F5 Ren`, `F7 Next`, `F8 Zoom`, `F6 Close`, and
  `F10 Detach`.
- Built-in layout fallback strings now use the same compact 80-column action
  bar when `nomux action bar` is unavailable inside the pane.
- Small-width bars still fall back to compact `Actions`/`Help` output.
- This does not replace real terminal validation of physical F-key behavior.

## 2026-06-02 Release Gate Script

Result:

- Overall: Pass for expected blocked behavior against the current incomplete
  dogfood matrix.
- Release impact: prevents accidental release-ready claims while required
  validation rows still contain `TODO` or `Not run`.

Command:

```bash
scripts/manual/validation_report.sh --self-test
scripts/manual/validation_report.sh --list-labels
scripts/manual/release_gate.sh --self-test
scripts/manual/release_gate.sh
```

Observed:

- The validation report self-test passed, covering GitHub-compatible anchor
  generation, matrix row cell normalization, and local versus SSH matrix
  skeleton defaults.
- The validation report label list prints the exact required dogfood matrix
  environment labels and rejects unknown labels unless explicitly overridden for
  exploratory evidence.
- The gate self-test passed, covering a fully releasable matrix, missing
  required rows, incomplete evidence links, missing validation-log anchors,
  linked evidence sections with remaining `TODO`s, missing `Overall: Pass`,
  missing `Scoped:` decisions, and `Partial pass` / `Evidence only` cells.
- The gate exited `1` and listed the still-unvalidated real environment rows:
  Linux local terminal, macOS Terminal.app, iTerm2, VS Code integrated
  terminal, basic xterm-compatible terminal, SSH to Linux host, existing tmux
  session, and existing Zellij session.
- The supplemental Codex PTY smoke row is marked `N/A` for out-of-scope cells
  so it does not block the release gate by itself.

## 2026-06-02 Bounded SSH Smoke Helper

Result:

- Overall: Partial pass for helper self-test and dry-run coverage only; live
  SSH host execution was not run in this environment.
- Release impact: improves repeatability of SSH preflight checks, but does not
  close the required `SSH to Linux host` validation row.

Environment:

- OS environment: Linux non-interactive test run
- NoMux commit before helper change: `b2c2d49`
- Helper: `scripts/manual/ssh_smoke.py`
- Report generator: `scripts/manual/validation_report.sh`

Commands:

```bash
python3 -m py_compile scripts/manual/ssh_smoke.py
cargo test --test manual_validation_scripts ssh_smoke -- --nocapture
scripts/manual/ssh_smoke.py --self-test
scripts/manual/ssh_smoke.py --dry-run --host example.invalid --remote-dir /srv/nomux --workspace ssh-doc-smoke
scripts/manual/validation_report.sh --self-test
scripts/manual/validation_report.sh --label "Linux local terminal" --nomux-bin target/debug/nomux
scripts/manual/release_gate.sh --self-test
```

Observed:

- The helper documents that it is a bounded SSH environment smoke and does not
  replace human-attached SSH validation.
- Dry-run output prints the target host, remote repo directory, workspace name,
  and planned checks without opening an SSH connection.
- The live helper path is designed to use a remote temporary `NOMUX_HOME`,
  assert `nomux doctor` reports `ssh=true`, create a detached workspace, list it
  from a separate SSH command, and clean it up.
- `validation_report.sh` supports explicit `--label`, `--nomux-bin`,
  `--allow-custom-label`, and `--append-log` options so validators do not have
  to rely on environment variables and shell redirection for required row
  evidence.
- The release gate self-test now covers `Bounded SSH smoke` as a supplemental
  row and rejects attempts to promote that row to `Pass`.

Remaining validation:

- Run the helper against a real Linux SSH host that already has the same commit
  built.
- Run the human-attached `SSH to Linux host` checklist, including physical
  function-key bytes, disconnect/reconnect behavior, copy/scrollback,
  full-screen program behavior, nested mux behavior, and discoverability.

## 2026-06-02 Local Preflight Wrapper

Result:

- Overall: Pass for the bounded local preflight wrapper in this Codex Linux
  environment; this does not replace human-attached validation.
- Release impact: reduces the chance that validators skip or reorder required
  preflight checks before filling the dogfood matrix.

Environment:

- OS environment: Linux non-interactive test run
- Helper: `scripts/manual/preflight_validation.sh`

Commands:

```bash
cargo test --test manual_validation_scripts preflight_validation
scripts/manual/preflight_validation.sh --self-test
scripts/manual/preflight_validation.sh --dry-run --ssh-host example.invalid --ssh-remote-dir /srv/nomux
scripts/manual/preflight_validation.sh
```

Observed:

- The wrapper documents the bounded local validation sequence in one place:
  non-interactive validation, PTY F-key smoke, pane-program smoke, nested-mux
  smoke, small-terminal smoke, validation-report self-test, and release-gate
  self-test.
- `--dry-run` prints the command plan without creating sessions.
- `--ssh-host` and `--ssh-remote-dir` include the bounded SSH smoke in the same
  plan when a remote host is available.
- The full wrapper run passed `phase0_validation.sh`, `pty_fkey_smoke.py`,
  `pty_program_smoke.py`, `nested_mux_smoke.py`,
  `pty_small_terminal_smoke.py`, `validation_report.sh --self-test`, and
  `release_gate.sh --self-test`.

Remaining validation:

- Complete the required human-attached terminal, SSH, nested mux, full-screen
  program, small-terminal, and copy/scrollback matrix rows.

## 2026-06-02 F-Key Evidence Gate Hardening

Result:

- Overall: Pass for release-gate and report-generator self-tests.
- Release impact: prevents false release-ready claims where `F-key actions` is
  marked `Pass` without physical key byte evidence and observed behavior for
  every required F-key.

Environment:

- OS environment: Linux non-interactive test run
- Scope: validation tooling only; not human-attached F-key validation

Commands:

```bash
bash -n scripts/manual/validation_report.sh scripts/manual/release_gate.sh scripts/manual/preflight_validation.sh
scripts/manual/validation_report.sh --self-test
scripts/manual/release_gate.sh --self-test
cargo test --test manual_validation_scripts validation_report_label_generates_required_row_scope -- --nocapture
```

Observed:

- `validation_report.sh` now generates a structured `Key / Physical bytes /
  Observed behavior` table for F2/F3/F4/F5/F6/F7/F8/F10.
- `release_gate.sh --self-test` proves a required row with `F-key actions =
  Pass` fails when that table is absent or incomplete, even if the evidence
  section says `Overall: Pass`.
- The gate accepts a releasable `F-key actions` cell only when all required
  F-key rows have non-placeholder byte evidence and non-placeholder observed
  behavior.

Remaining validation:

- Capture the actual physical key bytes and behavior in each real target
  terminal row.

## 2026-06-02 Matrix Cell Evidence Gate Hardening

Result:

- Overall: Pass for release-gate and report-generator self-tests.
- Release impact: prevents false release-ready claims where individual dogfood
  matrix cells are marked `Pass` without row-specific evidence.

Environment:

- OS environment: Linux non-interactive test run
- Scope: validation tooling only; not human-attached validation

Commands:

```bash
scripts/manual/release_gate.sh --self-test
scripts/manual/validation_report.sh --self-test
cargo test --test manual_validation_scripts validation_report_label_generates_required_row_scope -- --nocapture
```

Observed:

- `validation_report.sh` now generates a `Matrix Cell Evidence` table covering
  core create/reconnect, F-key actions, SSH/nested reconnect, full-screen
  programs, small terminal, and copy/scrollback.
- `release_gate.sh --self-test` proves a required `Pass` cell fails without a
  matching completed `Matrix Cell Evidence` row, even when the evidence section
  has `Overall: Pass`.
- Scoped cells still require a matching `Scoped:` decision, while the other
  `Pass` cells in the same row continue to require matrix-cell evidence.

Remaining validation:

- Fill the matrix-cell evidence table with observed facts for every real
  target environment before changing any required matrix cell to `Pass`.

## 2026-06-02 Manual Checklist Gate Hardening

Result:

- Overall: Pass for release-gate and report-generator self-tests.
- Release impact: prevents false release-ready claims where a generated manual
  checklist is left unchecked in a linked evidence section.

Environment:

- OS environment: Linux non-interactive test run
- Scope: validation tooling only; not human-attached validation

Commands:

```bash
scripts/manual/release_gate.sh --self-test
scripts/manual/validation_report.sh --self-test
cargo test --test manual_validation_scripts validation_report_label_generates_required_row_scope -- --nocapture
```

Observed:

- `validation_report.sh` now states that checklist items must be checked,
  replaced with result notes, or explicitly scoped before a row can be marked
  releaseable.
- `release_gate.sh --self-test` proves a required evidence section with an
  unchecked `- [ ]` item is blocked, even if the section otherwise has
  `Overall: Pass`, matrix-cell evidence, and F-key evidence.

Remaining validation:

- During real dogfood runs, replace every generated checklist item with checked
  evidence or a scoped decision before marking the matching row releaseable.

## 2026-06-02 Matrix Update Helper

Result:

- Overall: Pass for helper self-test and focused integration tests.
- Release impact: reduces manual row-copying errors after a real dogfood
  evidence section is completed.

Environment:

- OS environment: Linux non-interactive test run
- Helper: `scripts/manual/apply_validation_result.py`
- Scope: validation tooling only; not human-attached validation

Commands:

```bash
python3 scripts/manual/apply_validation_result.py --self-test
cargo test --test manual_validation_scripts apply_validation_result -- --nocapture
```

Observed:

- The helper reads a completed validation-log section by anchor, extracts the
  generated `Matrix Cell Evidence` table, and builds the matching dogfood
  matrix row.
- It updates required human matrix rows only, and refuses unknown labels.
- It refuses evidence sections that still contain `TODO` or unchecked checklist
  items, so it cannot apply incomplete generated reports.
- `--dry-run` prints the replacement row without modifying
  `docs/dogfood-matrix.md`.

Remaining validation:

- Use the helper after each real terminal/SSH/nested dogfood run, then run
  `scripts/manual/release_gate.sh`.

## 2026-06-02 Linux PTY F-Key Action Smoke

Result:

- Overall: Pass for a bounded Codex PTY smoke; this does not replace real
  terminal, SSH, nested mux, macOS, full-screen program, copy, or scrollback
  validation.
- Release impact: reduces risk for generated F-key bindings, but does not
  close the manual validation backlog.

Environment:

- OS environment: Linux Codex PTY
- Backend: `zellij 0.43.1`
- NoMux commit: `afddf8c`
- NoMux version: `0.1.0`
- NoMux state: isolated `NOMUX_HOME=/tmp/tmp.fbgQMyRvat`

Commands and interaction:

```bash
NOMUX_HOME=/tmp/tmp.fbgQMyRvat target/debug/nomux new --layout simple f3-csi-pty
# dismissed Zellij first-run overlay with Esc
# sent F3 as ESC [13~
# sent F4 as ESC [14~
# sent F7 as ESC [18~
# sent F8 as ESC [19~
# sent F10 as ESC [21~
NOMUX_HOME=/tmp/tmp.fbgQMyRvat target/debug/nomux sessions
NOMUX_HOME=/tmp/tmp.fbgQMyRvat target/debug/nomux kill f3-csi-pty --yes
```

Observed:

- The attached Zellij client opened in the PTY and displayed the NoMux action
  bar with `F2`, `F3`, `F7`, `F8`, `F6`, and `F10`.
- `F3` split the focused pane right and produced an additional pane shown as
  `Pane #3`.
- `F4` split the focused pane down and produced an additional pane shown as
  `Pane #4`.
- `F7` moved focus; the highlighted pane frame changed.
- `F8` zoomed the focused action/help pane to full screen.
- `F10` detached cleanly and Zellij printed `Bye from Zellij!`.
- After detach, `nomux sessions` showed `f3-csi-pty` as `running`.
- Cleanup removed the NoMux workspace.

Additional PTY observation:

- In a prior attached PTY with `NOMUX_HOME=/tmp/tmp.x6zfZvQNCW`, `F2` sent as
  `ESC O Q` opened a new shell pane shown as `Pane #4`.
- Sending `ESC O R` immediately detached/ended that PTY client instead of
  producing a clean F3 split signal. Because `ESC [13~` did split right in the
  focused rerun, this is recorded as a terminal-sequence caveat for the Codex
  PTY rather than a confirmed NoMux binding failure.

Remaining manual validation:

- F2/F3/F4/F5/F6/F7/F8/F10 in real terminals with physical keys, including
  terminals that send SS3 function-key sequences.
- F6 close-pane confirmation and postconditions in a real attached terminal.
- SSH reconnect after disconnect.
- Nested tmux and nested Zellij.
- Full-screen pane programs: `nvim`, `less`, `htop`, REPL, and AI CLI if
  available.
- macOS Terminal.app.
- iTerm2.
- Terminal copy and scrollback fallback.

## 2026-06-02 Repeatable PTY F-Key Smoke Helper

Result:

- Overall: Pass for the repeatable helper in the Codex Linux PTY environment.
- Release impact: improves repeatability of bounded attached-client smoke
  coverage, but does not close the real terminal, SSH, nested mux, macOS, or
  full-screen pane-program release gates.

Environment:

- OS environment: Linux Codex PTY
- Backend: `zellij 0.43.1`
- NoMux binary: `target/debug/nomux`
- NoMux version: `0.1.0`
- NoMux commit before script-only change: `4d514c2`
- Helper: `scripts/manual/pty_fkey_smoke.py`

Commands and interaction:

```bash
scripts/manual/pty_fkey_smoke.py --help
scripts/manual/pty_fkey_smoke.py
```

Observed helper output:

```text
NOMUX_HOME=/tmp/nomux-pty-smoke.wqy2qsgs
NoMux binary=/home/os/Dropbox/projects/nomux/target/debug/nomux
send F2 SS3
send F3 CSI
send F4 CSI
send F7 CSI
send F8 CSI
send F8 CSI restore
send F6 CSI
send F10 CSI
pty-fkey-smoke	running	/tmp/nomux-pty-smoke.wqy2qsgs/layouts/simple.kdl	nomux-3ee1ce80-4e9a-445d-bcf5-00c3732de188	2 panes	shell, actions
PTY F-key smoke passed.
```

What the helper asserts:

- NoMux action bar appears in an attached PTY.
- `F2` sent as `ESC O Q` creates a visible new pane.
- `F3` sent as `ESC [13~` creates a visible split.
- `F4` sent as `ESC [14~` creates a visible split.
- `F7` triggers a screen repaint after focus movement.
- `F8` zooms a pane with the NoMux action/help content visible.
- A second `F8` restores the pane layout.
- `F6` closes a focused idle temporary pane while the session remains usable.
- `F10` detaches cleanly and leaves the workspace listed as running.
- Cleanup kills the temporary workspace and removes the temporary
  `NOMUX_HOME`.

Remaining F6 limitation:

- This helper only covers idle-pane close in a temporary PTY workspace. It does
  not prove running-pane confirmation/clarity in real terminals or full-screen
  programs.

## 2026-06-02 Linux PTY Attached Detach Smoke

Environment:

- OS environment: Linux Codex PTY
- Backend: `zellij 0.43.1`
- NoMux state: isolated temporary `NOMUX_HOME`

Commands and interaction:

```bash
NOMUX_HOME=/tmp/tmp.Ou8uWVgNNW target/debug/nomux new --layout simple local-pty
# dismissed Zellij first-run overlay with Esc
# sent F10 as ESC [21~
NOMUX_HOME=/tmp/tmp.Ou8uWVgNNW target/debug/nomux sessions
NOMUX_HOME=/tmp/tmp.Ou8uWVgNNW target/debug/nomux kill local-pty --yes
```

Result:

- The attached Zellij client opened in the PTY and displayed the NoMux action
  bar with `F10 Detach`.
- Sending F10 detached the client and Zellij printed `Bye from Zellij!`.
- `nomux sessions` then showed `local-pty` as `running` with the generated
  `simple.kdl` layout and pane summary `shell, actions`.
- The test workspace was removed with `nomux kill local-pty --yes`.

Follow-up fix:

- A bare `nomux` run from a non-TTY with one running workspace tried to auto
  attach and Zellij failed with `ENOTTY`.
- NoMux now auto-attaches only when stdin is a terminal. In non-TTY contexts it
  lists the running workspace and prints `Attach with: nomux attach <name>`.
- Regression coverage:
  `cargo test --test cli_smoke default_command_lists_single_running_workspace_when_not_a_terminal`.

## 2026-06-01 Phase 3 Automated Status

Automated verification:

```bash
cargo fmt --check
cargo test
git diff --check
```

Result:

- Phase 3 CLI surfaces are covered by automated tests: fuzzy picker, command
  history, pane presets, layout previews, session summaries, contextual help,
  and mouse-disabled fallback.
- Non-interactive dogfood validation is repeatable through
  `scripts/manual/phase0_validation.sh`.
- `scripts/manual/phase0_validation.sh` now runs every command under a timeout
  and asserts expected success/failure text for invalid config, missing
  attached client guards, duplicate workspace rejection, running-workspace
  cleanup refusal, palette session discovery, terminal fallback help,
  unsupported CLI detach, and stale cleanup after an external backend kill.
- The timeout wrapper now falls back from GNU `timeout` to `gtimeout` or
  Python `subprocess.run(..., timeout=...)`; the Python path was verified with
  `NOMUX_VALIDATION_FORCE_PYTHON_TIMEOUT=1 scripts/manual/phase0_validation.sh`.
- `scripts/manual/phase0_validation.sh` rejects pre-existing `nomux-*` Zellij
  backend sessions unless `NOMUX_VALIDATION_ALLOW_EXISTING_NOMUX_SESSIONS=1`
  is set, because global Zellij state can otherwise appear as unmanaged
  sessions in an isolated `NOMUX_HOME` run.
- `scripts/manual/phase0_validation.sh` and `scripts/manual/pty_fkey_smoke.py`
  serialize through a shared temporary lock so concurrent validation runs cannot
  create cross-run `nomux-*` backend contamination.
- SSH and physical terminal validation now have a concrete checklist in
  `scripts/manual/ssh_validation.md`.
- Manual validation remains required for SSH, small terminals, physical F-key
  behavior, and interactive pane programs.

## 2026-06-01 Phase 4 Daemon Decision

Decision artifact:

```text
prompts/daemon-decision.md
```

Result:

- No local daemon is implemented now.
- Current needs are covered by NoMux metadata, Zellij backend queries, generated
  config/keybindings, and explicit CLI commands.
- The remaining known gaps are manual terminal validation gaps, not
  daemon-required behavior.
- Future daemon triggers, privacy boundaries, lifecycle behavior, and graceful
  degradation requirements are documented before any daemon work begins.

## 2026-06-01 Manual Validation Artifacts

Created:

```text
scripts/manual/phase0_validation.sh
scripts/manual/ssh_validation.md
```

Executed:

```bash
scripts/manual/phase0_validation.sh
```

Environment:

- OS environment: Linux container/local terminal
- Backend: `zellij 0.43.1`
- NoMux state: isolated temporary `NOMUX_HOME`

Result:

- Built the binary with `cargo build`.
- Verified `nomux version`, default no-session start path, `doctor`, `NO_COLOR`
  plus `TERM=dumb`, layout list/preview, saved command listing/picker, pane
- preset listing, palette queries, palette help, and compact ASCII action bar
  output.
- Verified saved-command no-match copy and duplicate workspace rejection.
- Created detached `phase0-dev` and `monitor` workspaces with the real backend.
- `nomux sessions` showed both workspaces as running with pane summaries.
- Killed `phase0-dev` through NoMux and killed `monitor` externally through
  Zellij, then verified stale metadata reporting and `nomux cleanup monitor
  --yes`.
- The final session list was empty.

Still requires human-attached validation:

- physical F2/F3/F4/F5/F6/F7/F8/F10 behavior,
- SSH reconnect after disconnect,
- nested tmux/Zellij behavior,
- full-screen pane programs such as `nvim`, `less`, `htop`, and REPLs.

## 2026-06-01 Linux Local Backend Smoke

Environment:

- OS environment: Linux container/local terminal
- Backend: `zellij 0.43.1`
- NoMux state: isolated temporary `NOMUX_HOME`

Commands:

```bash
tmp_home=$(mktemp -d)
NOMUX_HOME="$tmp_home" target/debug/nomux start monitor --detach
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
NOMUX_HOME="$tmp_home" target/debug/nomux kill monitor --yes
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
rm -rf "$tmp_home"
```

Result after fix:

```text
Started workspace monitor (...)
Reconnect with: nomux attach monitor
Tip: NoMux sessions show F-key actions. Press F10 to detach.
monitor running /tmp/.../layouts/monitor.kdl nomux-...
Killed workspace monitor
No NoMux workspaces found.
```

Finding:

- Initial run falsely showed the new monitor workspace as `stale`.
- Cause: `zellij list-sessions` colorizes session names with ANSI escape codes.
- Fix: NoMux now requests `zellij list-sessions --no-formatting` for backend
  calls and still strips ANSI escape sequences defensively before parsing
  session names.
- Regression coverage: `tests/zellij_parse.rs`.

Remaining manual validation:

- Interactive attach/detach flow in a real terminal.
- SSH terminal.
- Existing tmux session.
- Existing Zellij session.
- Full-screen pane programs (`nvim`, `less`, `htop`, REPL).

Generated config validation:

- NoMux materializes `NOMUX_HOME/zellij/config.kdl`.
- `zellij --config <generated-config> setup --check` accepted equivalent
  F-key bindings for `NewPane`, split right/down, rename pane, close focus,
  and `Detach`.
- A local detached monitor smoke using the generated config showed `monitor`
  as `running`, then `nomux kill monitor --yes` removed the backend session.
- Human terminal validation of the physical F-key behavior is still required.

## 2026-06-01 Phase 2 Pane Actions

Automated verification:

```bash
cargo test --test cli_smoke --test control_executor
```

Backend/config validation:

```bash
zellij --config "$NOMUX_HOME/zellij/config.kdl" setup --check
```

Result:

- `nomux action resize increase right` dispatches `zellij action resize increase right`.
- `nomux action zoom` dispatches `zellij action toggle-fullscreen`.
- `nomux action focus-next` dispatches `zellij action focus-next-pane`.
- `nomux action focus left` dispatches `zellij action move-focus left`.
- Generated F7/F8 bindings for focus-next and zoom are accepted by Zellij 0.43.1 config validation.

## 2026-06-01 Diagnostics And Stale Cleanup

Environment:

- OS environment: Linux container/local terminal
- Backend: `zellij 0.43.1`
- NoMux state: isolated temporary `NOMUX_HOME`

Diagnostics commands:

```bash
NO_COLOR=1 TERM=dumb TMUX=/tmp/tmux \
  SSH_CONNECTION='127.0.0.1 123 127.0.0.1 22' \
  NOMUX_HOME="$tmp_home" target/debug/nomux doctor

printf '[ui]\nunicode = "ascii"\n' > "$tmp_home/config.toml"
NOMUX_HOME="$tmp_home" target/debug/nomux doctor
```

Result:

- `doctor` reported Zellij `0.43.1`.
- Missing config and metadata were described as defaults/first-run creation.
- `TERM=dumb`, `NO_COLOR`, SSH, and tmux were reflected in terminal warnings.
- `unicode = "ascii"` config parsed successfully.

Stale cleanup commands:

```bash
NOMUX_HOME="$tmp_home" target/debug/nomux start monitor --detach
zellij kill-session "$backend_session"
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
NOMUX_HOME="$tmp_home" target/debug/nomux cleanup monitor --yes
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
```

Result:

- After external backend kill, `nomux sessions` showed `monitor` as `stale`.
- The sessions output printed the cleanup command.
- `nomux cleanup monitor --yes` removed metadata.
- A following `nomux sessions` showed no workspaces.

## 2026-06-01 Saved Command CLI

Automated verification:

```bash
cargo test --test cli_smoke --test config_state
```

Result:

- `nomux command list` prints user/project saved commands.
- `nomux command add` and `nomux command remove` update user config.
- `nomux command run` shows the saved command before execution.
- Saved commands execute as direct argv through `zellij action new-pane --`,
  including quoted arguments, apostrophes, and backslashes, without implicit
  `sh -lc`.
- Unknown saved commands fail before backend action.
- `doctor` reports invalid project config and config validation names the
  offending file path instead of allowing project overrides to mask invalid
  user config.

## 2026-06-01 Phase 2 Pane Navigation Actions

Automated verification:

```bash
cargo test --test control_actions --test control_executor --test cli_smoke --test layout_resolution
```

Result:

- `nomux action focus-next`, `focus-previous`, `focus <direction>`,
  `resize <increase|decrease> [direction]`, and `zoom` dispatch to Zellij
  action commands.
- The action help and 80-column action bar expose focus-next and zoom.
- Generated NoMux Zellij config binds `F7` to `FocusNextPane` and `F8` to
  `ToggleFocusFullscreen`.

## 2026-06-01 Command Picker

Automated verification:

```bash
cargo test --test cli_smoke command_pick
```

Result:

- `nomux command pick` lists saved commands and a generic custom-command path
  without waiting for terminal input.
- `nomux command pick --query <text>` filters saved commands and clearly
  distinguishes no matches from empty saved-command config.
- The picker surface avoids promoting AI-specific tools to top-level product
  identity.
- `nomux command pick --run <name> --workspace <workspace>` reuses saved command
  execution and opens a new pane.

## 2026-06-01 Command History

Automated verification:

```bash
cargo test --test cli_smoke command_run_shows_saved_command_and_executes_without_shell_wrapper
cargo test --test cli_smoke command_pick_run_executes_selected_saved_command
```

Result:

- Saved command launches append to local command history after the backend pane
  action succeeds.
- `nomux command history` prints recent launches with saved command name,
  requested workspace, and command text.
- History covers direct `command run` and `command pick --run` paths.
- History remains local NoMux metadata and does not store terminal output,
  command output, environment variables, or secrets.

## 2026-06-01 Pane Presets

Automated verification:

```bash
cargo test --test config_state pane_presets
cargo test --test cli_smoke preset
```

Result:

- Config supports `[[pane_presets]]` entries with a name and optional command.
- Project pane presets override user presets by name and append project-only
  presets.
- `nomux pane preset list` and the shorter `nomux preset list` show shell and
  command presets.
- `nomux pane preset run <name>` and `nomux preset run <name>` open either a
  new shell pane or a direct-argv command pane without implicit `sh -lc`.

## 2026-06-01 Unified Palette

Automated verification:

```bash
cargo test --test cli_smoke palette
```

Result:

- `nomux palette --query <text>` searches core actions, running NoMux
  workspaces, saved commands, pane presets, built-in layouts, and help topics.
- Palette rows show the kind, label, and exact command a user can run.
- `nomux palette --run <query> --workspace <workspace>` reuses the existing
  execution path for a matching pane preset.
- The palette is a Phase 3 discovery surface; it does not replace the default
  `nomux` reconnect lobby or `nomux sessions`.
- This closes the Phase 3 gap where `nomux command pick` was only a
  saved-command picker, not a general zero-memorization operation surface.

## 2026-06-01 Mouse Action Bar Decision

Automated verification:

```bash
cargo test --test cli_smoke action_bar_remains_keyboard_first_when_mouse_is_disabled
```

Result:

- With `ui.mouse = "disabled"`, `nomux action bar` still exposes keyboard-first
  labels such as `F2 New` and `F10 Detach`.
- The current CLI-rendered action bar does not claim clickable behavior.
- True mouse-click dispatch requires an in-session Zellij plugin or equivalent
  event receiver; it is deferred until that plugin is justified and scoped.

## 2026-06-01 Phase 2 Workflow Smoke

Environment:

- OS environment: Linux container/local terminal
- Backend: `zellij 0.43.1`
- NoMux state: isolated temporary `NOMUX_HOME`

Commands:

```bash
cargo build
NOMUX_HOME="$tmp_home" target/debug/nomux command add tests -- cargo test
NOMUX_HOME="$tmp_home" target/debug/nomux command add server --long-running -- cargo run
NOMUX_HOME="$tmp_home" target/debug/nomux command list
NOMUX_HOME="$tmp_home" target/debug/nomux command pick
NOMUX_HOME="$tmp_home" target/debug/nomux new --layout dev --detach phase2-dev
NOMUX_HOME="$tmp_home" target/debug/nomux start monitor --detach
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
NOMUX_HOME="$tmp_home" target/debug/nomux kill phase2-dev --yes
NOMUX_HOME="$tmp_home" target/debug/nomux kill monitor --yes
NOMUX_HOME="$tmp_home" target/debug/nomux sessions
```

Result:

- `command list` showed `tests` and long-running `server`.
- `command pick` showed saved commands and the generic custom-command path.
- `new --layout dev --detach phase2-dev` created a detached dev workspace.
- `start monitor --detach` created a detached monitor workspace.
- `sessions` showed both `phase2-dev` and `monitor` as running with materialized
  `dev.kdl` and `monitor.kdl` layouts.
- `kill ... --yes` removed both backend sessions and final `sessions` showed no
  NoMux workspaces.

Still requires an interactive attached terminal:

- Running `nomux action run -- <custom command>` in a live pane.
- Running `nomux command run <saved>` or `nomux command pick --run <saved>` in
  an attached NoMux workspace.
- Physical F-key validation for F2/F3/F4/F5/F6/F7/F8/F10.

## 2026-06-01 Richer Session Info

Automated verification:

```bash
cargo test --test workspace_commands sessions_include_metadata_backed_pane_summary
cargo test --test cli_smoke sessions_show_metadata_backed_pane_summary
```

Result:

- `WorkspaceSummary` includes metadata-backed pane count and pane label/command
  summaries for managed workspaces.
- `nomux sessions` prints those details for NoMux-managed workspaces.
- Unmanaged backend-only sessions remain explicit as unknown instead of
  inventing pane details.

Still not validated in this environment:

- macOS Terminal.app.
- iTerm2.
- True remote SSH.
- Interactive Zellij attach/detach in a human terminal.
- Full-screen pane programs (`nvim`, `less`, `htop`, REPL).

## 2026-06-02 Kill Workspace Safety Copy

Automated verification:

```bash
cargo test --test workspace_commands kill_requires_confirmation_and_removes_metadata
cargo test --test cli_smoke kill_without_yes_explains_workspace_project_and_consequences
```

Result:

- Unconfirmed `nomux kill <workspace>` refuses before calling the backend.
- The refusal names the workspace, shows the project path when known, warns
  that running commands will terminate, and prints the exact
  `nomux kill <workspace> --yes` confirmation command.
- Confirmed `nomux kill <workspace> --yes` still kills the backend session and
  removes NoMux metadata.

## 2026-06-02 Exited Backend Session Status

Automated verification:

```bash
cargo test --test zellij_parse list_sessions_parser_marks_exited_resurrectable_sessions
cargo test --test workspace_commands sessions_do_not_report_exited_backend_sessions_as_running
cargo test --test cli_smoke sessions_show_exited_backend_sessions_without_calling_them_running
```

Result:

- Zellij `list-sessions --no-formatting` rows containing
  `(EXITED - attach to resurrect)` are parsed as exited backend sessions.
- Managed NoMux metadata backed by an exited Zellij session is shown as
  `exited`, not `running`.
- `nomux sessions` explains that exited workspaces are not running and can be
  attached to resurrect or killed to remove the backend session.
- Plain `nomux` does not treat exited sessions as the single running workspace
  auto-attach path because only `ReconciledState::Normal` is auto-attached.

## 2026-06-02 Doctor Stale Metadata Diagnostic

Automated verification:

```bash
cargo test --test cli_smoke doctor_reports_stale_metadata_with_cleanup_hint
cargo test --test cli_smoke doctor_does_not_report_exited_backend_session_as_stale_metadata
```

Result:

- `nomux doctor` still reports metadata directory status.
- When backend sessions can be listed and a metadata file points to a missing
  backend session, `doctor` reports `stale=1`.
- Metadata backed by an exited/resurrectable Zellij session is not reported as
  stale.
- The metadata diagnostic includes the cleanup hint
  `nomux cleanup <name> --yes`.

## 2026-06-02 Manual Validator Locking

Automated verification:

```bash
NOMUX_VALIDATION_FORCE_PYTHON_TIMEOUT=1 scripts/manual/phase0_validation.sh
scripts/manual/pty_fkey_smoke.py
```

Result:

- The non-interactive Phase 0 validator and bounded PTY F-key smoke both use a
  shared temporary validation lock before creating real `nomux-*` Zellij
  backend sessions.
- The PTY smoke prints the lock path in its evidence output.
- Both validators release the lock during cleanup.

## 2026-06-02 Linux PTY Pane Program Smoke

Environment:

- Host: Codex Linux PTY
- Base commit: `5fb9d91`; change set under validation adds the pane-program
  smoke helper and related docs/tests.
- Helper: `scripts/manual/pty_program_smoke.py`
- Scope: bounded automated PTY smoke, not human-attached terminal validation

Commands:

```bash
cargo test --test manual_validation_scripts
scripts/manual/pty_program_smoke.py --self-test
scripts/manual/pty_program_smoke.py --dry-run
scripts/manual/pty_program_smoke.py
```

Observed output summary:

```text
run vim: full-screen editor
run less: full-screen pager
run htop: full-screen monitor
run python3: REPL
run node: REPL
probe vim: full-screen editor
probe less: full-screen pager
probe htop: full-screen monitor
probe python3: REPL
probe node: REPL
PTY pane-program smoke passed.
```

Result:

- Overall: Partial pass
- Release impact: does not close the human-attached matrix rows, but reduces
  risk before manual full-screen pane-program validation.
- Full-screen pane-program behavior: bounded PTY smoke passed for `vim`,
  `less`, `htop`, Python REPL, and Node REPL.
- Detach after pane-program probes: `F10` detached and `nomux sessions` still
  listed the workspace as running before cleanup.

Remaining manual validation:

- Real terminal copy/scrollback usability while full-screen pane programs are
  focused.
- Physical F-key bytes and matching behavior in Linux terminal, macOS
  Terminal.app, iTerm2, VS Code terminal, xterm-compatible terminals, SSH,
  nested tmux, and nested Zellij.
- AI CLI pane-program validation where an interactive AI CLI is available and
  safe to exercise manually.

## 2026-06-02 Attach And Release Gate Hardening

Automated verification:

```bash
cargo test --test workspace_commands
cargo test --test cli_smoke palette_run_detach_points_to_f10_instead_of_unsupported_action_api
scripts/manual/validation_report.sh --self-test
scripts/manual/release_gate.sh --self-test
```

Result:

- `nomux attach <workspace>` now allows metadata-backed exited Zellij sessions
  to attach/resurrect instead of contradicting the `nomux sessions` guidance.
- `nomux attach` without a selector chooses the only attachable metadata-backed
  workspace when stale metadata is also present.
- The palette still discovers detach, but `nomux palette --run detach` now
  points users to the working `F10` binding instead of attempting the
  unsupported Zellij action API.
- The release gate now rejects duplicate required matrix rows, duplicate
  validation-log anchors, row/evidence anchor mismatches, `N/A` outside known
  non-applicable cells, and scoped cells without matching `Scoped:` evidence.

## 2026-06-02 Linux Nested Mux Smoke

Environment:

- Host: Codex Linux PTY
- Helper: `scripts/manual/nested_mux_smoke.py`
- Available muxes: `tmux 3.4`, `zellij 0.43.1`
- Scope: bounded automated nested-mux smoke, not human-attached nested-mux
  validation

Commands:

```bash
cargo test --test manual_validation_scripts
scripts/manual/nested_mux_smoke.py --self-test
scripts/manual/nested_mux_smoke.py --dry-run
scripts/manual/nested_mux_smoke.py
```

Observed output summary:

```text
run tmux: real nested tmux session
run zellij-env: nested Zellij diagnostic env smoke
probe tmux: real nested tmux session
tmux nested smoke passed.
probe zellij-env: nested Zellij diagnostic env smoke
zellij-env nested diagnostic smoke passed.
Nested mux smoke passed.
```

Result:

- Overall: Partial pass
- Release impact: does not close the human-attached `Existing tmux session` or
  `Existing Zellij session` matrix rows, but reduces nested-mux regression risk.
- Existing tmux behavior: bounded smoke created a tmux session, confirmed
  `nomux doctor` reports `tmux=true` and `nested-mux`, created a detached NoMux
  workspace from inside tmux, listed it as running, and killed it cleanly.
- Existing Zellij behavior: bounded diagnostic smoke confirmed `nomux doctor`
  reports `zellij=true` and `nested-mux` when `ZELLIJ` is present. Real nested
  Zellij interaction still requires a human-attached terminal.

Remaining manual validation:

- Physical F-key bytes and behavior inside existing tmux.
- Physical F-key bytes and behavior inside existing Zellij.
- Nested mux copy/scrollback, small terminal, full-screen pane-program, and
  human discoverability behavior.

## 2026-06-02 Guided Default Lobby

Automated verification:

```bash
cargo test --test cli_smoke default_lobby
cargo test --test cli_smoke sessions_command_remains_plain_tabular_without_lobby_chrome
cargo test --test workspace_commands default_action_shows_lobby_when_running_workspace_has_recovery_rows
```

Result:

- Bare `nomux` with multiple running workspaces now shows a guided lobby with
  exact `nomux attach <workspace>` commands instead of only tabular metadata.
- Bare `nomux` with exited or stale metadata now shows exact resurrect, kill,
  or cleanup commands next to the relevant row.
- Guided lobby rows are ordered by actionability: running, exited, stale, then
  unmanaged backend sessions.
- `nomux sessions` remains plain tabular output without lobby-only labels, so
  existing script-oriented inspection stays stable.

## 2026-06-02 Narrow Action Bar Detach Cue

Automated verification:

```bash
cargo test --test control_executor action_bar_shortens_to_fit_width_and_ascii_mode
cargo test --test cli_smoke action_bar_supports_ascii_and_small_width
```

Result:

- The compact action bar still fits within the requested width.
- At narrow ASCII widths, the fallback now preserves a concrete `F10` detach
  cue instead of collapsing to only generic `Actions` / `Help` text.
- Release impact: improves small-terminal discoverability, but does not close
  the real-terminal small-width matrix rows because physical terminal rendering
  and function-key delivery still require human-attached validation.

## 2026-06-02 Supplemental Smoke Gate Guard

Automated verification:

```bash
scripts/manual/release_gate.sh --self-test
scripts/manual/release_gate.sh
```

Result:

- The release gate self-test now covers the supplemental `Codex Linux PTY
  smoke` matrix row.
- Supplemental bounded-smoke cells must remain `Partial pass...` or
  `N/A: bounded smoke only`; they cannot be promoted to `Pass` or `Scoped:`
  release cells.
- Supplemental evidence links must point to existing validation-log anchors.
- The real release gate still blocks on the required human-attached matrix
  rows, so bounded smoke evidence cannot accidentally make the MVP look
  release-ready.

## 2026-06-02 Linux PTY Small Terminal Smoke

Environment:

- Host: Codex Linux PTY
- Helper: `scripts/manual/pty_small_terminal_smoke.py`
- PTY dimensions: 40 columns x 12 rows
- Scope: bounded automated narrow PTY smoke, not human-attached small-terminal
  validation

Commands:

```bash
cargo test --test manual_validation_scripts
scripts/manual/pty_small_terminal_smoke.py --self-test
scripts/manual/pty_small_terminal_smoke.py --dry-run --cols 36 --rows 10
scripts/manual/pty_small_terminal_smoke.py
```

Observed output summary:

```text
small terminal dimensions=40x12
send F10 CSI
pty-small-terminal-smoke	running	...	2 panes	shell, actions
PTY small-terminal smoke passed.
```

Result:

- Overall: Partial pass
- Release impact: reduces small-terminal regression risk, but does not close
  the real-terminal small-width matrix rows.
- The 40x12 attached PTY showed a NoMux/action cue, accepted the `F10` detach
  sequence, and left the workspace listed as running before cleanup.

Remaining manual validation:

- Real terminal resizing and visual legibility.
- Physical F-key delivery at narrow sizes.
- Copy/scrollback behavior in real terminal emulators while narrow.

## 2026-06-02 Interactive Validation Wrapper

Automated verification:

```bash
cargo test --test manual_validation_scripts interactive_validation
bash -n scripts/manual/interactive_validation.sh scripts/manual/preflight_validation.sh
scripts/manual/interactive_validation.sh --dry-run --label "Linux local terminal" --nomux-bin target/debug/nomux
```

Result:

- Overall: Partial pass
- Release impact: reduces manual dogfood setup friction, but does not close any
  required release-gate matrix row.
- `scripts/manual/interactive_validation.sh` prints the target row, binary
  under test, evidence-template command, human checklist location, apply
  command, and final release-gate command.
- The helper explicitly states that it supports human-attached terminal
  validation and does not mark matrix rows as pass.
- `scripts/manual/preflight_validation.sh` now includes the wrapper self-test so
  future preflight runs catch wrapper regressions before manual dogfood testing.

## 2026-06-02 Matrix Apply Strictness

Automated verification:

```bash
cargo test --test manual_validation_scripts apply_validation_result
python3 -m py_compile scripts/manual/apply_validation_result.py
scripts/manual/apply_validation_result.py --self-test
scripts/manual/release_gate.sh --self-test
```

Result:

- Overall: Partial pass
- Release impact: prevents the matrix updater from writing rows that the
  release gate would immediately reject, but does not close any required
  human-attached dogfood row.
- `scripts/manual/apply_validation_result.py` now rejects `Pass` cells with
  placeholder evidence summaries.
- It rejects `F-key actions = Pass` unless the validation section includes a
  complete physical-key byte and observed-behavior table for F2/F3/F4/F5/F6/F7/F8/F10.
- Scoped matrix cells now require an explicit `- Scoped: ...` decision line;
  the scoped value appearing only inside the Matrix Cell Evidence table is not
  enough. `scripts/manual/release_gate.sh --self-test` covers the same rule.

## 2026-06-02 Phase 3.5B B5 Harmless Plugin Dispatch Code Proof

Automated verification:

```bash
cd plugins/nomux-app-shell
cargo test -- --nocapture
cargo build --target wasm32-wasip1
```

Result:

- Overall: Partial pass
- Release impact: proves the plugin has a compiled, tested harmless dispatch
  plan, but does not close the attached-terminal plugin runtime gate.
- `About Probe` maps to `zellij:about` via a floating plugin dispatch plan.
- The top-bar click region for `About Probe` maps to the same dispatch plan.
- The plugin requests only `OpenTerminalsOrPlugins` and
  `MessageAndLaunchOtherPlugins` for this proof.
- The plugin still needs human-attached validation to confirm keyboard
  activation, mouse activation, floating-pane placement, and focus return.

## 2026-06-02 Phase 3.5B B6 Plugin Packaging Decision

Superseded on 2026-06-02 by **App-Shell Plugin Auto/Fallback Integration**:
current code uses `ui.app_shell = "auto"`, which enables the plugin only when
`$NOMUX_HOME/plugins/nomux_app_shell.wasm` exists and otherwise keeps the
fallback strip.

Automated verification:

```bash
cargo test --test manual_validation_scripts app_shell_plugin_packaging_decision_keeps_fallback_default -- --nocapture
```

Result:

- Overall: Pass for packaging/default-enablement decision documentation.
- Release impact: keeps the one-command install story honest while the app-shell
  plugin remains unvalidated in a real attached terminal.
- The plugin is optional spike work.
- The plugin is not bundled with the one-command installer.
- The plugin is not enabled by default.
- The fallback UI remains the default product surface.
- Advanced users may build the plugin locally for validation only.

Remaining limitation:

- Runtime mouse delivery, keyboard activation, floating-pane placement, focus
  return, and release artifact packaging still need proof before plugin mode can
  become a default or advertised clickable product surface.

## 2026-06-02 Phase 3.5E E3 Reconnect Menu And Fallback Hints

Automated verification:

```bash
cargo test --test control_menu session_menu_exposes_attach_switch_entry_for_reconnect -- --nocapture
cargo test --test cli_smoke visible_controls_have_cli_and_help_fallbacks -- --nocapture
```

Result:

- Overall: Partial pass for E3.
- Release impact: reconnect is visible in the shared Session menu metadata and
  fallback help now shows both `nomux` and `nomux attach <name>`.
- `Session -> Attach / Switch...` maps to `MenuAction::SessionLobby`.
- `nomux help actions` includes `Attach / Switch`, `nomux`, and
  `nomux attach <name>` as fallback recovery commands.
- Palette session rows already expose concrete `nomux attach <workspace>`
  commands when sessions exist.

Remaining limitation:

- Plugin-mode Session menu behavior is still deferred until Task E4 provides a
  structured session data path and a validated plugin picker surface.

## 2026-06-02 Phase 3.5C C4 Conservative Tab Actions

Automated verification:

```bash
zellij action --help
cargo test --test control_executor -- --nocapture
cargo test --test control_menu -- --nocapture
cargo test --test cli_smoke tab_actions_dispatch_to_zellij_and_close_requires_confirmation -- --nocapture
cargo test --test cli_smoke palette_exposes_tab_actions -- --nocapture
cargo test --test cli_smoke visible_controls_have_cli_and_help_fallbacks -- --nocapture
```

Result:

- Overall: Pass for conservative CLI/backend tab actions.
- Release impact: Tabs are now first-class in the NoMux action/menu metadata
  without depending on the clickable plugin path.
- Local Zellij 0.43.1 help exposes `new-tab`, `go-to-next-tab`,
  `go-to-previous-tab`, `rename-tab`, and `close-tab`.
- `nomux action new-tab`, `next-tab`, `previous-tab`, `rename-tab <label>`,
  and `close-tab --yes` dispatch to those Zellij actions.
- `close-tab` has a distinct confirmation message and does not reuse pane-close
  wording.
- The Tabs menu now exposes New Tab, Next Tab, Previous Tab, Rename Tab, and
  Close Tab.
- `nomux help actions` and `nomux palette --query tab` expose tab command
  fallbacks.

Deferred:

- Advanced tab movement and tab list/go-to-tab flows remain out of scope until
  their help text and UX are clearer.

## 2026-06-02 Phase 3.5E E4 Structured Session Data Prerequisite

Automated verification:

```bash
cargo test --test cli_smoke sessions_json_emits_structured_reliable_fields_without_fake_live_state -- --nocapture
```

Result:

- Overall: Partial pass for E4 data-path prerequisites.
- Release impact: future plugin/session-picker code can consume structured
  session data instead of parsing human table output.
- `nomux sessions --json` emits an array of rows with display name, backend
  session, project path when known, state, layout, pane count, and pane summary.
- JSON output does not include `attached` or `last_used`, because NoMux does
  not yet have reliable evidence for those values.

Remaining limitation:

- The plugin session picker surface, row click handling, attach/switch
  dispatch, and kill confirmation UI are still deferred until plugin runtime
  validation and command-permission strategy are proven.

## 2026-06-02 Phase 3.5D D1-D2 Shared Status Model And Fallback Integration

Automated verification:

```bash
cargo test --test control_status -- --nocapture
cargo test --test control_executor action_bar -- --nocapture
```

Result:

- Overall: Pass for CLI-side status model and fallback integration.
- Release impact: current fallback bar and future plugin status can share the
  same wording for reliable context and recovery hints.
- `StatusContext` covers workspace, tab label/index, configured mouse state,
  explicitly supplied pane count, and fallback hints.
- Status rendering is width bounded and keeps `[Alt] Menu`, `[F1/?] Help`, and
  `[F10] Detach` visible when possible.
- The fallback action bar now uses `StatusContext` for its prefix.
- Unknown pane count remains omitted. Explicitly supplied pane count appears as
  reliable context.

Remaining limitation:

- Plugin bottom status/top-only mode is still deferred until the attached
  plugin placement and focus behavior are validated.

## 2026-06-02 Phase 3.5C C5 Plugin Dispatch Matrix

Automated verification:

```bash
cargo test --test manual_validation_scripts app_shell_plugin_readme_documents_dispatch_matrix -- --nocapture
```

Result:

- Overall: Partial pass for C5 bridge planning.
- Release impact: prevents plugin dispatch from expanding without a documented
  action-by-action bridge, permission, confirmation/prompt, and failure-message
  plan.
- The plugin README now includes a dispatch matrix for pane, tab, layout,
  session, help, and user-defined command entries.
- Safe non-destructive Zellij actions are candidates for direct plugin API
  dispatch only after attached-terminal focus validation.
- Close Pane and Close Tab remain confirmation-only until plugin confirmation UI
  is implemented and manually validated.
- Rename flows remain prompt-only until plugin prompt UI is implemented and
  manually validated.
- Detach stays a visible `F10` action instead of pretending plugin click detach
  is currently proven.
- User-defined commands are not wired before Phase 3.5F config validation and
  confirmation metadata.

Remaining limitation:

- Actual plugin menu rendering and dispatch code still depend on real
  attached-terminal validation for focus return, mouse delivery, and placement.

## 2026-06-02 Phase 3.5E E3 Plugin Session Hint

Automated verification:

```bash
cd plugins/nomux-app-shell
cargo test -- --nocapture
cargo build --target wasm32-wasip1
cd ../..
cargo test --test manual_validation_scripts plugin_mouse_probe_checklist_names_required_human_observations -- --nocapture
```

Result:

- Overall: Pass for code-level plugin Session fallback hint.
- Release impact: the plugin no longer implies that the in-plugin session
  picker exists before E4. It shows `Session picker: Run: nomux` instead.
- Keyboard activation of the Session item is covered by plugin unit tests.
- Top-bar click mapping for Session is covered by plugin unit tests.
- Manual validation checklist now includes the Session hint observation.

Remaining limitation:

- Real click delivery and focus return for the Session hint still require an
  attached Zellij terminal.

## 2026-06-02 Phase 3.5C C5 Plugin Failure Messages

Automated verification:

```bash
cd plugins/nomux-app-shell
cargo test -- --nocapture
cargo build --target wasm32-wasip1
```

Result:

- Overall: Pass for code-level plugin failure messaging.
- Release impact: plugin dispatch failures now show a short visible message
  instead of implying success when the host does not return a pane id.
- Native unit tests stub the Zellij host call and assert the plugin shows
  `Could not open zellij:about`.
- The WASM build still compiles against the real Zellij plugin API.

Remaining limitation:

- Real runtime success/failure behavior still requires attached Zellij
  validation because this process is not an attached plugin host.

## 2026-06-02 Phase 3.5F F1 User-Defined Menu Entry Config

Automated verification:

```bash
cargo test --test config_state menu_entries -- --nocapture
cargo test --test config_state project_menu_entries_extend_user_entries_by_label -- --nocapture
```

Result:

- Overall: Pass for user-defined menu entry config schema and validation.
- Release impact: users can define future menu entries in config without
  changing Zellij config, while rendering/execution remains deferred.
- `[[menu_entries]]` supports `label`, `menu = "Commands"`, `command`,
  `confirm`, and `danger = "destructive"`.
- `confirm` defaults to `true`.
- `danger = "destructive"` requires `confirm = true`.
- NoMux does not infer danger from command text.
- User/project configs merge by label, matching saved command and pane preset
  behavior.

Remaining limitation:

- Rendering menu entries under Commands and executing them from plugin UI remain
  Phase 3.5F F2/F3 work.

## 2026-06-02 Phase 3.5F F2 User Entries In Commands Menu

Automated verification:

```bash
cargo test --test control_menu -- --nocapture
```

Result:

- Overall: Pass for shared CLI/menu metadata rendering.
- Release impact: config-defined menu entries can now appear under the shared
  Commands menu model without changing Zellij config or executing anything
  during menu construction.

Observed:

- `default_menu_bar()` remains built-in only for callers without loaded config.
- `menu_bar_with_user_entries(&entries)` appends configured entries under
  `Commands` after built-in `Saved Commands`.
- User entries preserve the configured label, command string, confirmation
  flag, and danger metadata.
- Safe entries with `confirm = true` are marked as caution.
- `danger = "destructive"` entries are marked destructive and keep
  confirmation metadata.

Remaining limitation:

- Plugin UI rendering/execution for configured commands remains deferred until
  plugin mouse/focus/resize validation and confirmation UI are proven.

## 2026-06-02 Phase 3.5F F3 Saved Prompt Metadata

Automated verification:

```bash
cargo test --test config_state saved_prompts -- --nocapture
cargo test --test control_menu saved_prompts -- --nocapture
```

Result:

- Overall: Pass for shared config/menu saved-prompt metadata.
- Release impact: saved prompts can be represented as named text templates and
  made discoverable in the shared Commands menu model without executing shell
  commands.

Observed:

- `[[saved_prompts]]` supports `name` and `text`.
- Empty names, empty text, and duplicate prompt names are rejected with
  actionable messages.
- User/project configs merge prompts by name, matching other configured
  workflow lists.
- Saved prompts render after configured command entries as `Prompt: <name>` so
  they are visually distinct from process-running command entries.
- Prompt menu items carry `MenuAction::SavedPrompt { text }` metadata only and
  are marked safe.

Remaining limitation:

- Plugin UI insertion/copy behavior for saved prompts remains deferred until
  plugin prompt handling and confirmation flows are implemented and validated.

## 2026-06-02 README Workflow Metadata Documentation

Automated verification:

```bash
cargo test --test manual_validation_scripts readme_documents_user_workflow_config_metadata -- --nocapture
```

Result:

- Overall: Pass for README coverage of Phase 3.5F workflow metadata.
- Release impact: keeps public docs aligned with the new config schema while
  avoiding false claims about unvalidated clickable plugin behavior.

Observed:

- The config example now includes `[[menu_entries]]` and `[[saved_prompts]]`.
- The README documents `menu = "Commands"`, `confirm`, and
  `danger = "destructive"` for configured command entries.
- The README explicitly says saved prompts are text templates and that NoMux
  does not run prompts as shell commands.
- Runtime plugin UI for configured command clicks, destructive confirmations,
  and saved-prompt insertion/copy remains documented as deferred.

## 2026-06-02 Palette Workflow Metadata Discoverability

Automated verification:

```bash
cargo test --test cli_smoke palette -- --nocapture
```

Result:

- Overall: Pass for keyboard-first palette discoverability of Phase 3.5F
  workflow metadata.
- Release impact: users can now find configured workflow entries and saved
  prompts through `nomux palette` while plugin runtime execution remains gated.

Observed:

- `[[menu_entries]]` appear as `workflow` palette rows.
- Workflow rows show the configured command and mark confirmation-required
  entries with `(confirmation required)`.
- `[[saved_prompts]]` appear as `prompt` palette rows with text-template
  recovery text.
- `nomux palette --run <workflow>` refuses with a clear message instead of
  executing configured workflow metadata.
- `nomux palette --run <prompt>` refuses with a clear message because saved
  prompts are text templates, not shell commands.

Remaining limitation:

- Confirmed execution of configured workflows and prompt insertion/copy remain
  deferred until a validated confirmation/prompt UI exists.

## 2026-06-02 Contextual Help For Workflow Metadata

Automated verification:

```bash
cargo test --test cli_smoke contextual_help_actions_and_commands_are_discoverable -- --nocapture
```

Result:

- Overall: Pass for contextual CLI help discoverability.
- Release impact: users can find configured workflow entries and saved prompts
  through `nomux help commands`, `nomux help palette`, and `nomux help config`
  without reading the README.

Observed:

- `nomux help commands` mentions `[[menu_entries]]`, `[[saved_prompts]]`, and
  that palette workflow/prompt rows are not run yet.
- `nomux help palette` explains that rows may show exact commands or recovery
  text, and that workflow/prompt rows are discoverable-only until UI support is
  implemented.
- `nomux help config` documents `menu = "Commands"`,
  `danger = "destructive" requires confirm = true`, and saved prompts as text
  templates rather than shell commands.

## 2026-06-02 Doctor Workflow Metadata Counts

Automated verification:

```bash
cargo test --test cli_smoke doctor_summarizes_configured_workflow_metadata_counts -- --nocapture
cargo test --test cli_smoke doctor_reports_invalid -- --nocapture
```

Result:

- Overall: Pass for doctor config visibility.
- Release impact: users can confirm that NoMux sees their saved commands,
  workflow menu entries, saved prompts, and pane presets without waiting for
  plugin UI support.

Observed:

- Valid config now reports counts for `saved_commands`, `menu_entries`,
  `saved_prompts`, and `pane_presets` in the `Config:` doctor line.
- Invalid user/project config still reports `Config: invalid` and names the
  config path and validation error.

## 2026-06-02 Sessions JSON Recovery-State Coverage

Automated verification:

```bash
cargo test --test cli_smoke sessions_json -- --nocapture
```

Result:

- Overall: Pass for structured session JSON recovery-state coverage.
- Release impact: future plugin/session-picker work has stronger evidence that
  the existing `nomux sessions --json` data path exposes reliable states
  without fake live fields.

Observed:

- Running metadata-backed sessions include reliable display name, backend
  session, project path, layout, pane count, and pane summary.
- Exited backend sessions serialize with `state = "exited"`.
- Stale metadata serializes with `state = "stale"` and keeps metadata-backed
  project/layout fields.
- Unmanaged backend sessions serialize with `state = "unmanaged"` and omit
  metadata-only fields such as project path and pane count.
- JSON rows still omit `attached` and `last_used`.

## 2026-06-02 App-Shell Plugin Auto/Fallback Integration

Automated verification:

```bash
cargo test --test layout_resolution --test config_state --test cli_smoke
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
```

Result:

- Overall: Pass for code-level plugin layout integration and plugin menu unit
  behavior.
- Release impact: generated layouts now use a real top app-shell plugin pane
  when `$NOMUX_HOME/plugins/nomux_app_shell.wasm` exists, and automatically use
  the compact fallback strip when it does not.

Observed:

- `ui.app_shell = "auto"` is the default.
- `ui.app_shell = "plugin"` requires the WASM artifact and errors with the
  expected install path if it is absent.
- `ui.app_shell = "fallback"` keeps the non-clickable fallback strip.
- The plugin renders a compact two-row top menu/status surface with `Session`,
  `Pane`, `Tabs`, `Layout`, `Commands`, and `Help`.
- Plugin unit tests cover keyboard menu navigation, mouse category selection,
  visible pane shortcuts, session fallback hints, and close-pane confirmation.

Remaining limitation:

- This process is not an attached Zellij plugin host, so real mouse delivery,
  focus return, and resize behavior still require
  `scripts/manual/plugin_runtime_probe.sh --skip-build` in a live NoMux/Zellij
  terminal.

## 2026-06-02 Plugin Session And Commands Pickers

Automated verification:

```bash
cargo test
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1
```

Result:

- Overall: Pass for code-level recent-session metadata, structured session JSON,
  plugin session picker, and plugin Commands picker behavior.
- Release impact: the plugin no longer leaves `Session -> Attach / Switch...`
  as a plain hint. It can load `nomux sessions --json`, render session rows,
  and use Zellij session switching for running/exited rows.

Observed:

- Workspace metadata now updates `updated_at` on successful attach.
- `nomux sessions --json` includes `last_used_at` when reliable metadata exists.
- Session picker rows sort recent sessions before older sessions within the
  same state.
- The plugin parses session JSON, renders selected session rows, and maps rows
  to attach/switch or recovery commands.
- The plugin parses `nomux action menu --json --plugin-release`, renders
  configured command and saved prompt rows, runs safe configured commands in a
  new command pane, asks Enter confirmation for config-confirmed commands, and
  inserts saved prompt text through `WriteToStdin`.

Remaining limitation:

- This is still not live attached-terminal proof. Mouse delivery, focus return,
  prompt text insertion into the intended terminal pane, command-pane placement,
  F10 detach behavior, resize rendering, SSH/nested mux behavior, and copy
  behavior still need `scripts/manual/plugin_mouse_probe.md` in a real attached
  Zellij client.

## 2026-06-03 Final Install And Default Entrypoint Smoke

Automated verification:

```bash
cargo fmt
cargo test
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
scripts/manual/validation_report.sh --self-test
scripts/manual/release_gate.sh --self-test
scripts/manual/preflight_validation.sh --dry-run
./install.sh --dry-run
./install.sh --from-source --source-dir . --dry-run
./install.sh --from-source --source-dir .
nomux --version
nomux doctor
nomux sessions
scripts/manual/plugin_runtime_probe.sh --self-test
scripts/manual/plugin_layout_probe.sh --self-test
scripts/manual/interactive_validation.sh --self-test
NOMUX_PLUGIN_LAYOUT_PROBE_TIMEOUT=2 scripts/manual/plugin_layout_probe.sh --session codex-layout-ready-probe-1591025
```

Result:

- Overall: Pass for automated code tests, install behavior, source install,
  plugin artifact installation, non-interactive guards, and bounded PTY startup
  smoke.
- Release impact: bare interactive `nomux` now has a sensible default flow:
  start a new workspace when no sessions exist, attach the single running
  workspace, show a chooser for multiple/recovery rows, avoid nested Zellij
  starts, and avoid auto-start when non-interactive or when the backend is
  unavailable.

Observed:

- Installed command: `/home/os/.cargo/bin/nomux`.
- Installed version: `nomux 0.1.16`.
- Installed plugin artifact:
  `/home/os/.local/share/nomux/plugins/nomux_app_shell.wasm`.
- `nomux doctor` found Zellij 0.44.3 and reported
  `App Shell: mode=auto; plugin artifact found ...; new sessions use clickable
  app shell`.
- `nomux sessions` from the installed command reported no NoMux workspaces in
  this isolated checkout context.
- PTY smoke with a fake available backend wrote workspace metadata and called
  Zellij with the generated `simple.kdl` app layout.
- PTY smoke with a fake failing backend printed `nomux doctor` guidance and
  created no workspace metadata.
- The bounded real Zellij layout placement probe completed and cleaned up its
  throwaway `codex-layout-ready-probe-1591025` session.

Remaining limitation:

- Real attached-terminal validation is still required before marking required
  dogfood rows as `Pass`. This run did not physically click the plugin menu or
  prove live mouse delivery, focus return, resize behavior, F10 detach from the
  plugin host, SSH/nested terminal behavior, or copy/selection behavior in each
  target terminal.

## 2026-06-03 App Shell UX Implementation

Automated verification planned for this implementation:

```bash
cargo fmt --check
cargo test
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
nomux doctor
```

Result:

- `cargo fmt --check`: Pass.
- `cargo test`: Pass, including 92 CLI smoke tests and all manual validation
  contract tests.
- `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml`: Pass, 33
  plugin unit tests.
- `cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release`:
  Pass.
- `cargo install --path . --force`: Pass; replaced `/home/os/.cargo/bin/nomux`.
- Installed plugin artifact:
  `/home/os/.local/share/nomux/plugins/nomux_app_shell.wasm`.
- `nomux doctor`: Pass; reports Zellij 0.44.3 and clickable app shell artifact
  found.
- `scripts/manual/plugin_runtime_probe.sh --self-test`: Pass.
- `scripts/manual/plugin_layout_probe.sh --self-test`: Pass.
- `NOMUX_PLUGIN_LAYOUT_PROBE_TIMEOUT=3 scripts/manual/plugin_layout_probe.sh --session codex-app-shell-ux-probe-1780445339`:
  Pass; bounded Zellij layout placement probe completed and cleaned up.

Implemented behavior:

- Generated plugin layouts pass `workspace_name` to the app-shell plugin.
- The plugin subscribes to `TabUpdate`, `PaneUpdate`, and `ModeUpdate`.
- Row 2 shows workspace, pane count, focused pane, and non-normal Zellij mode
  when known.
- Multiple tabs render as a persistent clickable tab strip.
- Status and Tabs menu click targets support tab switching, `+ Tab`, `Prev`,
  `Next`, and `Leave F10`.
- Layout menu exposes direct `2 columns`, `2 rows`, `2x2 grid`, and `Reset`
  actions through a narrow `nomux action layout` bridge.
- Session menu uses `Switch workspace`, `New workspace`, and `Leave running`
  wording.
- Switch workspace opens a compact running/recent workspace picker with
  `Switch`, `Clean up`, `Prev`, `Next`, `New`, and `Refresh` controls.
- New workspace runs detached and reloads the picker rather than nesting an
  attach.
- Close pane and Close tab use clickable confirmation rows.
- Help text is contextual to the current tab/menu state.

Live attached validation still required:

- Workspace name visibility in a freshly generated NoMux workspace.
- Mouse clicking tabs, menu items, workspace picker controls, and confirmation
  buttons in a real Zellij client.
- Focus return after actions, especially after menu/plugin clicks.
- Resize behavior and row truncation at narrow widths.
- F10 Leave running from plugin host.
- Copy/selection behavior in terminal panes.

## 2026-06-03 Final App Shell UX Install Verification

Commands run after the final wording/layout cleanup:

```bash
cargo fmt --check
cargo test
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
cargo install --path . --force
install -d /home/os/.local/share/nomux/plugins
install -m 644 plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm /home/os/.local/share/nomux/plugins/nomux_app_shell.wasm
nomux doctor
nomux --version
scripts/manual/plugin_runtime_probe.sh --self-test
scripts/manual/plugin_layout_probe.sh --self-test
NOMUX_PLUGIN_LAYOUT_PROBE_TIMEOUT=3 scripts/manual/plugin_layout_probe.sh --session codex-app-shell-ux-final-1780445787
nomux action bar --width 120
nomux sessions
```

Result:

- Formatting, full Rust tests, plugin unit tests, and release WASM build:
  Pass.
- Installed CLI: `/home/os/.cargo/bin/nomux`, version `0.1.16`.
- Installed app-shell plugin:
  `/home/os/.local/share/nomux/plugins/nomux_app_shell.wasm`.
- `nomux doctor`: Pass; reports app shell mode `auto` and plugin artifact found.
- Bounded Zellij layout probe: Pass; session
  `codex-app-shell-ux-final-1780445787` completed and cleaned up.
- Installed fallback bar sanity output:
  `NoMux  Session | Pane | Tabs | Layout | Commands | Help` and
  `[F10] Leave  [F1/?] Help  [F2] New  [F3] Split→  [F4] Split↓`.

Remaining manual validation scope:

- Real mouse clicks, focus return, copy/selection, and resize behavior still need
  to be checked in the user's attached terminal, because the available runtime
  probe intentionally cannot prove human terminal mouse delivery.

Verifier follow-up:

- Removed a visible but unwired `Rename` control from the plugin Tabs row.
- Updated the plugin README and release-projection fixture so they no longer
  describe stale `Attach / Switch` / `Detach` labels or claim runtime JSON
  parsing is test-only.
- Re-ran `cargo fmt --check`, `cargo test`,
  `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml`, the release
  plugin build, `cargo install --path . --force`, plugin artifact install, and
  `nomux doctor`: Pass.
- Re-ran the bounded placement probe after the final reinstall:
  `NOMUX_PLUGIN_LAYOUT_PROBE_TIMEOUT=3 scripts/manual/plugin_layout_probe.sh --session codex-app-shell-ux-final2-1780446073`:
  Pass; completed and cleaned up.

## 2026-06-04 Plugin Split Placement Regression Check

Issue reproduced from an attached Zellij client after a prior smoke test only
covered the external CLI path. The app-shell plugin was dispatching split
through a shell bridge, which could leave the app-shell/plugin area as the
effective split target and create tiny panes near the top of the screen.

Commands and checks:

```bash
cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml split_new_pane_command_uses_near_current_pane_without_shell_bridge -- --nocapture
cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release
install -m 644 plugins/nomux-app-shell/target/wasm32-wasip1/release/nomux_app_shell.wasm /home/os/.local/share/nomux/plugins/nomux_app_shell.wasm
sha256sum /home/os/.local/share/nomux/plugins/nomux_app_shell.wasm
NOMUX_HOME=/home/os/.cache/nomux-plugin-split-live-1780528939 nomux new codex-live-plugin-split-1780528939
zellij --session nomux-d869ed76-7b16-4c78-9965-93d315a7e349 action list-panes --json --geometry --state --tab --all
```

Result:

- Regression unit test: Pass.
- Installed app-shell plugin hash:
  `f04512ef7c48aadf3069ab18a10af85e22c9c69a043eea4b783707711785755d`.
- Trusted attached session under `/home/os/.cache/...` rendered the real
  app-shell rows; a `/tmp` copy was rejected by Zellij permissions and was not
  counted as valid.
- Mouse/plugin `Split >` path produced two terminal panes below the two-row
  app shell, not top-row strips:
  - app-shell plugin: `pane_y=0`, `pane_rows=2`
  - left terminal: `pane_x=0`, `pane_y=2`, `pane_columns=40`,
    `pane_rows=22`
  - right terminal: `pane_x=40`, `pane_y=2`, `pane_columns=40`,
    `pane_rows=22`

Observed UX caveat:

- In the scripted mouse test, the first click into the app-shell row focused
  the plugin, and the second click activated the hotspot. Once activated, split
  placement was correct.

### Tab Indicator And Manager Implementation

| Check | Command | Result |
| --- | --- | --- |
| Row-1 indicator tests | `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_indicator_ -- --nocapture` | Pass |
| Row-count contract | `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml two_row_contract_ -- --nocapture` | Pass: row 3 remains empty; row 2 does not render full tab lists |
| CLI tab manager | `cargo test --test zellij_tabs -- --nocapture`; `cargo test --test cli_smoke tabs_ -- --nocapture` | Pass |

### Tab Indicator Final Verification And Install

| Check | Command | Result |
| --- | --- | --- |
| Focused regression suite | `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_indicator_ -- --nocapture`; `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml two_row_contract_ -- --nocapture`; `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_manager -- --nocapture`; `cargo test --test zellij_tabs -- --nocapture`; `cargo test --test cli_smoke tabs_ -- --nocapture` | Pass |
| Full automated suite | `cargo fmt --check`; `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml`; `cargo test` | Pass: plugin tests `67`; full Rust suite `288` root crate unit/integration/doc tests |
| Install and doctor | `cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release`; `cargo install --path . --force`; install plugin artifact; `nomux --version`; `nomux help tabs`; `nomux doctor` | Pass: installed `nomux 0.1.16`; `nomux help tabs` includes `nomux tabs --interactive` and `Tab N/M`; doctor reports app-shell artifact found and new sessions use clickable app shell |
| Installed hashes | `sha256sum /home/os/.cargo/bin/nomux /home/os/.local/share/nomux/plugins/nomux_app_shell.wasm` | CLI `c4201330b2d2ef236091660fd90d91dd1840da81f2328180863658ccddfbe22a`; plugin `05514076a5c91321e0db4d2320e4a8d4d93303833c281f37b312c7b8174b50e5` |
| Live tab manager smoke | Created `nomux-tab-manager-probe-1780536014`; inspected `zellij --session nomux-a9fb6a7e-e822-45d8-b3a1-fd7cfb5266dc action list-tabs --json`; listed panes with geometry; created a second tab with the same materialized app-shell layout; launched `zellij action new-pane --floating --close-on-exit -- sh -lc "printf '1\n\n' \| nomux tabs --interactive"`; cleaned up with `nomux kill ... --yes` and `zellij delete-session ... --force` | Pass for programmatic scope: initial and second tabs each had `nomux-app-shell` at `pane_y=0`, `pane_rows=2`, with shell panes at `pane_y=2`; Zellij tab JSON included `position`, `name`, and `tab_id`; the scripted floating manager pane exited and left `selectable_floating_panes_count=0`; cleanup removed metadata and the resurrectable backend session. Physical mouse click delivery was not claimed because this shell cannot generate a human terminal click into the attached client. |

### Follow-Up Review Pass

| Check | Command | Result |
| --- | --- | --- |
| Tab manager edge-case regressions | `cargo test --test zellij_tabs tab_manager_footer_uses_selected_row_id_not_any_row_id -- --nocapture`; `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml tab_manager_launcher_result_reports_opened_not_closed -- --nocapture` | Pass after fixes: footer close hint depends on the selected tab id, and app-shell launch result reports `Tab manager opened.` instead of implying the manager already closed |
| Clippy review | `cargo clippy --all-targets -- -D warnings`; `cargo clippy --manifest-path plugins/nomux-app-shell/Cargo.toml --all-targets -- -D warnings` | Pass |
| Final suite after review | `cargo fmt --check`; `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml`; `cargo test` | Pass: plugin tests `68`; root suite includes the additional tab parser edge-case test |
| Reinstall after review | `cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release`; `cargo install --path . --force`; install plugin artifact; `nomux --version`; `nomux help tabs`; `nomux doctor`; `sha256sum ...` | Pass: installed `nomux 0.1.16`; CLI `cbfa4491286a70cfd0d05140cbeaac02add1f13d017d6b3c412b1d23b6c67b5e`; plugin `cff96e6b2683c2f34a2e798fdbbff1429451d1cd083363d04072b8830dc87f2a` |

## 2026-06-05 Zellij Ownership Matrix

- Captured local `zellij --version`: `zellij 0.44.3`.
- Reviewed official Zellij docs listed in `docs/zellij-ownership-matrix.md`.
- Decision: NoMux wraps native managers/actions and owns only launcher, menu,
  safety prompts, docs, doctor/install, and optional saved commands/prompts.

## 2026-06-05 Native Zellij Bars Contract

- Generated and checked-in NoMux layouts include native Zellij `tab-bar` and
  `status-bar` panes by default.
- NoMux app shell is a guide/menu layer, not the primary tab/status renderer.
- Automated checks run:
  - `cargo test --test layout_contract`: Pass.
  - `cargo test --test layout_resolution`: Pass.
- Attached-terminal validation is still required for exact visual spacing after
  install.

## 2026-06-05 Thin-Layer Dogfood Gate

- Added required dogfood rows for native Zellij bars, NoMux keyboard/mouse menu
  paths, native session/layout manager launchers, workspace compatibility,
  missing-Zellij guidance, and nested-session avoidance.
- Updated the app-shell mouse probe to verify native Zellij tab/status bars stay
  visible and native managers are launched from the NoMux menu.
- Status: automated document/script checks are expected to pass; attached
  terminal mouse validation remains a manual evidence item.

## 2026-06-05 Thin Zellij Layer Verification

Commands:

- `cargo fmt --check`: PASS
- `cargo test`: PASS
- `cargo clippy --all-targets -- -D warnings`: PASS
- `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml`: PASS
- `cargo clippy --manifest-path plugins/nomux-app-shell/Cargo.toml --all-targets -- -D warnings`: PASS
- `cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release`: PASS
- `./install.sh --dry-run`: PASS
- `./install.sh --from-source --source-dir . --dry-run`: PASS
- `./install.sh --from-source --source-dir .`: PASS
- `nomux --version`: PASS, `nomux 0.1.16`
- `nomux doctor`: PASS
- `python3 scripts/manual/app_shell_e2e_probe.py --case render --session nomux-thin-layer-render-1780665630`: PASS
- `NOMUX_PLUGIN_LAYOUT_PROBE_TIMEOUT=3 scripts/manual/plugin_layout_probe.sh --session nomux-thin-layer-layout-1780665641`: PASS

Installed artifacts:

- CLI: `/home/os/.cargo/bin/nomux`,
  `f91f79e41ff219cfd7ee2f366b642336cbe804a798414547a9c53469559fca07`.
- App-shell plugin:
  `/home/os/.local/share/nomux/plugins/nomux_app_shell.wasm`,
  `09b521324c0cb425a4d914f7e462801dc03d469dfbe0c2ab06c9120da104dc6e`.
- Zellij: `zellij 0.44.3`.

Attached-terminal smoke:

- Native Zellij tab/status bars visible: PASS in bounded layout probe; attached
  human visual check NOT RUN.
- NoMux menu keyboard path: PASS in plugin unit tests; attached human `Alt+M`
  check NOT RUN.
- NoMux menu mouse path: NOT RUN, because this shell cannot generate a human
  click into an attached terminal client.
- Native session manager launcher: PASS in plugin unit tests; attached human
  menu activation NOT RUN.
- Native layout manager launcher: PASS in plugin unit tests; attached human
  menu activation NOT RUN.
- F10 leave/reconnect: covered by CLI/action tests; attached human keypress NOT
  RUN.

Notes:

- `nomux doctor` reports native Zellij detach, session manager, layout manager,
  and mouse resize as available. It also states that NoMux does not silently
  install or replace Zellij.
- Bounded render validation confirmed generated layout includes the two-row
  NoMux app shell plus native `zellij:tab-bar` and `zellij:status-bar`.
- Full mouse delivery, focus return, and copy/selection behavior remain manual
  terminal-client validation items in `scripts/manual/plugin_mouse_probe.md`.

## 2026-06-05 Session-First UX Hardening

Commands:

- `cargo fmt --check`: PASS
- `cargo test`: PASS
- `cargo clippy --all-targets -- -D warnings`: PASS
- `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml`: PASS
- `cargo clippy --manifest-path plugins/nomux-app-shell/Cargo.toml --all-targets -- -D warnings`: PASS
- `cargo build --manifest-path plugins/nomux-app-shell/Cargo.toml --target wasm32-wasip1 --release`: PASS
- `./install.sh --dry-run`: PASS
- `./install.sh --from-source --source-dir . --dry-run`: PASS
- `./install.sh --from-source --source-dir .`: PASS
- `nomux --version`: PASS, `nomux 0.1.16`
- `nomux doctor`: PASS
- `nomux | sed -n '1,80p'`: PASS, running sessions are shown first and 21
  recovery sessions are collapsed behind `nomux sessions` / `nomux workspaces`.
- `python3 scripts/manual/app_shell_e2e_probe.py --case render --session nomux-ux-hardening-render-1780671180`: PASS
- `NOMUX_PLUGIN_LAYOUT_PROBE_TIMEOUT=3 scripts/manual/plugin_layout_probe.sh --session nomux-ux-hardening-layout-1780671180`: PASS

Installed artifacts:

- CLI: `/home/os/.cargo/bin/nomux`,
  `889ac8abdd9798852f01d82fc47f20427433e3f9fc4d54ebb5333e3f427c41f4`.
- App-shell plugin:
  `/home/os/.local/share/nomux/plugins/nomux_app_shell.wasm`,
  `ac4e1b64b10e2b901551151476565d59bb3ed9a99ea4f9a9d0a2f1cc8aca8521`.
- Zellij: `zellij 0.44.3`.

Behavior checks:

- Default `nomux`: PASS. Running sessions remain visible; stale/recovery rows no
  longer flood the default lobby when attachable sessions exist.
- `Session -> New Session`: PASS in app-shell unit coverage. It dispatches
  `nomux new --switch` so an in-app new session switches the current client
  instead of creating a detached session that is hard to find.
- `nomux new --switch`: PASS in CLI smoke coverage for inside-Zellij switching.
- `nomux new --detach --switch`: PASS in CLI smoke coverage. The parser rejects
  the contradictory flags instead of guessing.
- Native Zellij session/layout managers: PASS in CLI/plugin tests. NoMux launches
  them as floating plugins on the focused tab with `--move-to-focused-tab`.
- Public wording: PASS in README/manual tests. User-facing copy now uses
  "session" as the primary term and keeps "workspace" as compatibility metadata.
- Follow-up copy audit: PASS. README no longer uses primary "workspace" wording
  for in-session layout help, app-shell JSON export, or palette attach rows;
  `nomux doctor` reports "session metadata files"; demo help says "app shell."

Not run:

- Real human mouse clicks, terminal-emulator copy behavior, and focus return in
  an attached desktop terminal. The automated probes verify layout and command
  dispatch, but they cannot prove a user click path through the local terminal
  emulator.

## 2026-06-05 Attached Terminal Follow-Up

Commands:

- `cargo fmt --check`: PASS
- `cargo test`: PASS after one transient fake-backend test failure was rerun
  directly and then the full suite passed.
- `cargo clippy --all-targets -- -D warnings`: PASS
- `cargo test --manifest-path plugins/nomux-app-shell/Cargo.toml`: PASS
- `cargo clippy --manifest-path plugins/nomux-app-shell/Cargo.toml --all-targets -- -D warnings`: PASS
- `python3 -m py_compile scripts/manual/pty_fkey_smoke.py`: PASS
- `./install.sh --from-source --source-dir .`: PASS
- `nomux help terminal`: PASS, includes Alt/Meta troubleshooting copy.

Installed artifacts:

- CLI: `/home/os/.cargo/bin/nomux`,
  `97c1584ff700e1bec945e5dfdba43802b3d2fc0efb45fcef6f51984726065f64`.
- App-shell plugin:
  `/home/os/.local/share/nomux/plugins/nomux_app_shell.wasm`,
  `ac4e1b64b10e2b901551151476565d59bb3ed9a99ea4f9a9d0a2f1cc8aca8521`.
- Zellij: `zellij 0.44.3`.

Fresh terminal evidence:

- PTY F-key smoke: PASS with
  `scripts/manual/pty_fkey_smoke.py --nomux-bin /home/os/.cargo/bin/nomux`.
  The probe now verifies F2/F3/F4 through actual Zellij terminal-pane counts
  instead of relying on stale fallback-bar text. It also exercised F7, F8,
  F6, and F10; after F10 the validation session remained listed as running.
- Bounded app-shell render/layout probes: PASS with fresh `nomux-followup-*`
  sessions.
- Real X11 xterm mouse split: PASS for installed plugin path. In an xterm
  session using `/home/os/.local/share/nomux/plugins/nomux_app_shell.wasm`,
  clicking the visible `Split >` control at window-relative coordinates
  `205,28` increased terminal panes from 1 to 2.
- Real X11 xterm `Alt+M`: PASS when xterm was configured with
  `XTerm*metaSendsEscape: true`; screenshot showed the Session menu open with
  `Zellij Sessions...`, `New Session`, `Leave running F10`, and `Kill session`.
- Default xterm `Alt+M`: observed terminal-specific failure where Alt produced
  text in the shell instead of opening the menu. `nomux help terminal` and the
  README now explain that Alt/Meta must send Esc-prefixed keys, or the user
  should use mouse/CLI fallbacks.
- Temp `/tmp` plugin copy: observed blank app-shell rows because Zellij plugin
  permissions are seeded only for plugin paths under `$HOME`. This matches the
  existing validation warning that `/tmp` plugin copies must not count as live
  plugin validation.

Still not fully automated:

- Physical human mouse behavior in the user's terminal emulator.
- Terminal copy/selection behavior with mouse mode on/off.
- F10 delivery in every terminal emulator; PTY F10 passed, while one xterm
  `xdotool key F10` attempt did not detach and appears terminal/WM specific.
