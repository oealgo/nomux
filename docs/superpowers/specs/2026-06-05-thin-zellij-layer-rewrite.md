# Thin Zellij Layer Rewrite

Date: 2026-06-05

## Goal

NoMux should become a thin beginner-friendly convenience layer above Zellij,
not a parallel multiplexer, not a second session model, and not a product that
hides the engine it depends on.

The public pitch should stay simple:

> NoMux is a beginner-friendly terminal session manager with persistent panes,
> tabs, reconnects, and visible controls.

The supporting documentation should clearly acknowledge:

> NoMux is built on top of Zellij. Zellij provides the multiplexer engine;
> NoMux adds friendlier launch, visible controls, safer prompts, and onboarding.

This avoids confusing beginners with "a wrapper around another strange tool" in
the first sentence while still being technically honest and respectful of
Zellij.

## Non-Goals

- Do not replace Zellij's native session manager.
- Do not replace Zellij's native tab bar or status bar.
- Do not build a custom advanced pane, tab, layout, or mouse system.
- Do not require users to define "projects" before NoMux becomes useful.
- Do not make saved commands, saved prompts, or pane presets mandatory.
- Do not claim NoMux is a new multiplexer engine.

## Product Boundary

Zellij owns:

- session runtime,
- detach/attach/resurrect mechanics,
- panes,
- tabs,
- layouts,
- floating panes,
- mouse resize/focus behavior,
- native session and layout managers,
- remote/watch/share features,
- low-level CLI actions.

NoMux owns:

- one-command beginner setup where feasible,
- `nomux` as the easy command to start or reconnect,
- beginner-friendly generated Zellij config,
- visible menu and command palette,
- plain-language labels for common actions,
- safer destructive confirmations,
- small local metadata only where it improves naming, cleanup, or discovery,
- docs that teach the pane/tab/session model gradually.

## Current Zellij Capability Inventory

Before implementation, refresh the Zellij capability map from official sources.
This should be a documented scrape/review step, not an assumption.

Sources to review:

- Zellij features page.
- Zellij installation page.
- Zellij session manager docs/tutorial.
- Zellij status-bar, tab-bar, compact-bar, and plugin alias docs.
- Zellij CLI actions reference.
- Zellij CLI control/recipes docs.
- Zellij layouts and layout-manager docs.
- Zellij plugin mouse/event API docs.
- Zellij release notes, especially 0.44+ native Windows, layout manager,
  remote attach, watch/share, mouse resize, click-to-open paths, new session
  manager, and expanded CLI automation.

Inventory output:

- Native feature name.
- Native command/key/plugin entry point.
- Whether it is mouse-capable.
- Whether it is discoverable enough for beginners.
- Whether NoMux should own, wrap, link to, or remove its competing feature.
- Known version requirement.

This inventory must be updated whenever NoMux claims a feature is unsupported
or hard to discover in Zellij.

## Terminology Rewrite

The current "workspace" language is too heavy and too close to a separate
product model. It should be demoted.

Preferred public terms:

- "session" for the running/reconnectable thing,
- "pane" and "tab" in the same sense as Zellij,
- "saved command" only for explicitly configured shortcuts,
- "profile" only if a future feature truly stores reusable startup settings.

Avoid as primary concepts:

- workspace,
- project,
- NoMux workspace manager,
- NoMux tab manager,
- NoMux layout manager.

Transitional rule:

- Existing commands such as `nomux workspaces` may remain temporarily for
  compatibility, but docs should move users toward `nomux sessions` and native
  Zellij session tools.

## UX Model

Running `nomux` should feel like a simple app entry point:

1. If Zellij is missing, explain exactly how to install or let the installer do
   it when the platform supports that safely.
2. If no relevant session exists, start a default Zellij session with NoMux
   beginner config.
3. If one relevant session exists, attach to it.
4. If multiple sessions exist, show a friendly chooser or open Zellij's native
   session manager.
5. Inside a session, keep native Zellij UI visible.
6. Add a small NoMux menu for discoverability, not as a full replacement UI.

## Menu Direction

Keep the menu, but make it a thin guide to Zellij and common user tasks.

Recommended categories:

- Session
- Pane
- Tab
- Layout
- Commands
- Help

These categories match the Zellij mental model. They are acceptable because
they teach Zellij's primitives instead of inventing NoMux ones.

Menu action rules:

- Prefer native Zellij actions where possible.
- Prefer opening native Zellij managers for rich flows.
- Keep NoMux actions for safe confirmations, command palette, and local
  metadata cleanup.
- Do not keep state-heavy custom managers unless Zellij lacks the workflow.

Session menu:

- Open Zellij session manager.
- New session.
- Leave running.
- Rename session if supported cleanly.
- Kill session with clear confirmation.
- Show NoMux session list only as a fallback or diagnostic view.

Pane menu:

- New pane.
- Split right.
- Split down.
- Close pane with confirmation.
- Focus next.
- Zoom.
- More pane controls should point to native Zellij pane mode.

Tab menu:

- New tab.
- Rename tab if supported cleanly.
- Close tab with confirmation.
- Next tab.
- Previous tab.
- Open native tab controls/help.

Layout menu:

- Open native Zellij layout manager when available.
- Reset/balance only if this can be implemented reliably.
- Keep simple starter layouts at session creation time.
- Do not continue fighting runtime layout replacement if Zellij handles it
  better.

Commands menu:

- Show saved commands only if configured.
- Show saved prompts only if configured.
- Otherwise show a compact empty state: "No saved commands configured."
- Avoid making command configuration central to the product.

Help menu:

- Explain pane, tab, session, leave/detach, and native Zellij shortcuts in
  beginner language.
- Link NoMux docs to Zellij docs where useful.
- Provide `nomux doctor`.

## Native Zellij Entry Points To Prefer

The implementation plan should verify these exact native paths against the
target Zellij version and use them before custom NoMux UI:

- Session manager: `zellij:session-manager`, default key path `Ctrl o` then
  `w`, and CLI/session-manager launch paths if available.
- Layout manager: default key path `Ctrl o` then `l`, plus layout action/CLI
  support where available.
- Detach: `zellij action detach` or native keybinding.
- Switch session: `zellij action switch-session` where available.
- Pane actions: `zellij action new-pane`, `close-pane`, `focus-next-pane`,
  `move-focus`, `resize`, `toggle-fullscreen`, `toggle-floating-panes`.
- Tab actions: `new-tab`, `close-tab`, `go-to-next-tab`,
  `go-to-previous-tab`, `rename-tab`, `query-tab-names`, `list-tabs`.
- Layout/state actions: `override-layout`, `dump-layout`,
  `next-swap-layout`, `previous-swap-layout`.
- Remote/observe features: `zellij watch`, web/share flows, and read-only
  sessions where supported.
- Mouse and viewport features: native mouse resize/focus, click-to-open file
  paths, and plugin mouse events.

If a native entry point exists but is not beginner-discoverable, NoMux should
wrap or link to it. If the entry point does not exist on the installed Zellij
version, NoMux should show a version-specific unsupported message instead of a
custom replacement unless the replacement is small and reliable.

## Status Bar And Native UI

NoMux should not try to replace the native Zellij status bar.

Desired default:

- Zellij native tab/status UI remains visible unless there is a strong reason
  to hide it.
- NoMux menu uses the smallest practical plugin footprint.
- NoMux status text should be short and contextual, not a constantly expanding
  second status bar.

The NoMux plugin may still be clickable, but it must not present fake buttons
where mouse events do not work. If plugin click handling is unreliable in a
terminal, the UI must read as keyboard-first.

## Metadata Simplification

Keep local metadata only if it provides real value:

- friendly name mapping,
- last-used ordering,
- known startup layout,
- cleanup explanation,
- saved command history.

Remove or demote metadata that creates a fake product model:

- "project" identity as a required concept,
- pane summaries that become stale and misleading,
- recent workspaces as a separate lifecycle from Zellij sessions,
- managers that disagree with Zellij's native session state.

If NoMux cannot keep metadata truthful, prefer native Zellij session state.

## Feature Retention Rule

Every NoMux feature must pass at least one of these tests:

- It makes a common Zellij action more discoverable without hiding Zellij's
  model.
- It makes a destructive action safer through clearer language or confirmation.
- It simplifies first run, install, attach, or recovery.
- It stores user intent that Zellij does not already know, such as a saved
  command or prompt.
- It provides a fallback when native Zellij UI is unavailable or confusing.

If a feature only duplicates native Zellij state or creates a second source of
truth, remove it from the primary path and keep it only as a compatibility or
diagnostic command.

Examples:

- Keep: `nomux doctor`, first-run launcher, simple menu, safer close/kill
  confirmations, saved command menu when configured.
- Wrap: native session manager, layout manager, pane split, tab navigation,
  detach, mouse mode.
- Remove or demote: custom workspace manager as primary UI, custom tab manager
  as primary UI, stale pane summaries as prominent status, runtime layout
  replacement that fights native layout manager.

## UI Acceptance Criteria

The thin layer should feel like a guide, not another multiplexer.

Default in-session UI:

- Native Zellij tab/status UI remains visible.
- NoMux menu is small and clearly optional.
- `Alt+M` or a visible clickable label opens the NoMux menu.
- Keyboard path works in terminals where mouse does not.
- Menu categories use Zellij terms: Session, Pane, Tab, Layout.
- Help explains those terms in beginner language.

The menu should not:

- occupy more rows than necessary,
- hide native Zellij tab state,
- show always-on fake controls that are not clickable,
- display stale metadata as live truth,
- require users to configure projects/profiles before useful operation.

## Modes

NoMux should support three conceptual operating modes, even if implementation
uses config names differently:

- Friendly default: native Zellij UI plus NoMux menu and beginner keybindings.
- Native/minimal: NoMux starts/configures Zellij but does not add persistent UI.
- Fallback: keyboard-first text hints when the plugin is unavailable.

The default should be friendly, but users who already know Zellij should be
able to reduce NoMux's visible footprint without losing the launcher.

## Installation Direction

The normal install path should not require users to know Rust, Cargo, Git, or
WASM.

Target:

```bash
curl -fsSL https://raw.githubusercontent.com/oldrichsmejkal/nomux/main/install.sh | sh
```

Installer responsibilities:

- install the `nomux` binary,
- install the NoMux app-shell plugin if enabled,
- check for `zellij`,
- give a clear next step if Zellij is missing,
- avoid modifying user Zellij config destructively,
- provide uninstall instructions.

Open question for implementation planning:

- Should NoMux install Zellij automatically when missing, or should it only
  print the official Zellij install command?

Recommendation:

- Default to explaining and prompting rather than silently installing Zellij.
  Silent backend install increases trust and maintenance risk. A later
  `install.sh --with-zellij` flag can opt in.

## Documentation Rewrite

README structure should become:

1. Beginner-facing headline and screenshot.
2. One-command install.
3. First run: `nomux`.
4. What users can do: reconnect, split panes, tabs, leave running, recover.
5. "Powered by Zellij" note in supporting text.
6. Menu overview.
7. Native Zellij relationship.
8. Configuration, saved commands, and advanced details later.

Docs should not lead with:

- workspace metadata schema,
- internal backend session names,
- plugin architecture,
- Rust/Cargo source build,
- project config.

Those belong in advanced sections.

Documentation must also include:

- A short "Powered by Zellij" note near the top.
- A clear "What NoMux adds" section.
- A clear "What Zellij still owns" or "Native Zellij features" section lower
  down.
- A migration note explaining old `workspaces` wording as compatibility.
- A small command table: start, reconnect, leave running, open menu, doctor.
- A warning that NoMux is not trying to replace Zellij.

Avoid:

- leading with Cargo/source build,
- leading with NoMux metadata,
- saying users do not need to know Zellij at all,
- claiming NoMux provides native multiplexer capability independently.

## Implementation Phases

### Phase 0: Zellij Capability Scrape And Ownership Matrix

Checklist:

- [ ] Review official Zellij install, features, session manager, status/tab
      bar, CLI actions, layouts, plugins, mouse, and release notes.
- [ ] Create an ownership matrix: native, wrap, NoMux-owned, remove/demote.
- [ ] Capture version-sensitive behavior such as detach, layout manager,
      switch-session, mouse resize, watch/share, and Windows support.
- [ ] Compare matrix against current NoMux README, CLI help, menu, and tests.
- [ ] Mark outdated assumptions and duplicated features.

Tests:

- [ ] Documentation test or grep check for removed stale claims.
- [ ] Manual `zellij action --help` / `zellij --version` capture in validation
      log for the local implementation target.

### Phase 1: Public Language Cleanup

Checklist:

- [ ] Rewrite README top section around sessions, not workspaces.
- [ ] Add clear but secondary "built on Zellij" note.
- [ ] Replace "terminal workspace" wording where it suggests a separate model.
- [ ] Fix stale detach wording.
- [ ] Move metadata/schema details lower.
- [ ] Update screenshot text if it says "workspaces" too prominently.
- [ ] Update docs that overpromise NoMux as a separate multiplexer.
- [ ] Add "What NoMux adds" and "What Zellij owns" sections.
- [ ] Add compatibility note for existing `workspaces` commands.

Tests:

- [ ] Add documentation smoke tests for required README phrases.
- [ ] Ensure README no longer says Zellij lacks native detach if current code
      supports it.

### Phase 2: Menu Ownership Cleanup

Checklist:

- [ ] Keep NoMux menu enabled.
- [ ] Reduce menu to guide/wrapper role instead of full app shell.
- [ ] Make Session menu open or point to native Zellij session manager first.
- [ ] Keep common pane/tab actions but implement them as native Zellij actions.
- [ ] Remove or demote custom tab/session managers from the main path.
- [ ] Make Commands menu optional and honest when no commands are configured.
- [ ] Add Help entries that teach Zellij terminology.
- [ ] Ensure native Zellij tab/status bars remain visible by default.
- [ ] Add native Zellij manager launchers where supported.
- [ ] Add graceful unsupported-version messages where not supported.

Tests:

- [ ] Plugin unit tests for menu labels and empty Commands behavior.
- [ ] Plugin unit tests that main categories remain visible at narrow widths.
- [ ] Attached-terminal smoke test: menu opens, click works where supported,
      keyboard path works everywhere.

### Phase 3: Session Flow Simplification

Checklist:

- [ ] Treat Zellij sessions as the source of truth.
- [ ] Keep NoMux metadata as optional friendly annotations.
- [ ] Make bare `nomux` choose start, attach, or session chooser cleanly.
- [ ] Remove "workspace manager" from the primary UI.
- [ ] Preserve compatibility aliases for existing commands.
- [ ] Rename user-facing labels from workspace to session where safe.
- [ ] Add native Zellij session manager launcher.
- [ ] Decide whether `nomux sessions` opens native manager, prints a chooser,
      or does both via flags.
- [ ] Ensure non-NoMux Zellij sessions are not treated as second-class unless
      there is a clear reason.

Tests:

- [ ] No sessions: starts default session.
- [ ] One session: attaches.
- [ ] Multiple sessions: chooser or native session manager appears.
- [ ] Stale metadata: clear cleanup path, no false running state.
- [ ] Existing non-NoMux Zellij sessions: shown or delegated without breaking.

### Phase 4: Installer And First-Run Trust

Checklist:

- [ ] Keep one-command NoMux install.
- [ ] Ensure normal release install avoids Rust/Cargo.
- [ ] Check Zellij presence.
- [ ] If Zellij missing, print a clear official install path.
- [ ] Consider explicit `--with-zellij` only after checksum/update policy is
      specified.
- [ ] `nomux doctor` explains CLI, plugin, Zellij, PATH, and config state.
- [ ] Include Zellij version compatibility and native feature availability in
      `nomux doctor`.
- [ ] Document exactly what the installer changes and how to undo it.

Tests:

- [ ] `install.sh --dry-run`.
- [ ] source install dry-run.
- [ ] missing-Zellij doctor path using fake PATH.
- [ ] installed plugin path check.
- [ ] uninstall/manual cleanup documentation check.

### Phase 5: Remove Or Archive Old Concepts

Checklist:

- [ ] Audit README, docs, prompts, tests, and CLI output for old workspace-first
      wording.
- [ ] Decide which `workspaces` commands remain as aliases.
- [ ] Mark compatibility commands clearly.
- [ ] Remove code paths that only exist to maintain custom managers if they are
      no longer primary.
- [ ] Keep migration notes for users who already have metadata.
- [ ] Preserve existing user metadata safely during the terminology transition.
- [ ] Avoid breaking old scripts unless a deprecation period is documented.

Tests:

- [ ] Backward compatibility tests for existing metadata.
- [ ] CLI alias tests.
- [ ] Snapshot tests for help output.

### Phase 6: Release Readiness And Dogfood

Checklist:

- [ ] Fresh install on a clean machine or clean user profile.
- [ ] Run `nomux` with no sessions.
- [ ] Run `nomux` with one Zellij session.
- [ ] Run `nomux` with multiple Zellij sessions.
- [ ] Open native Zellij session manager from NoMux.
- [ ] Open native Zellij layout manager from NoMux where supported.
- [ ] Use NoMux menu by keyboard.
- [ ] Use NoMux menu by mouse in at least one real terminal.
- [ ] Verify native Zellij tab/status bars are visible.
- [ ] Verify NoMux does not start nested sessions inside Zellij unexpectedly.
- [ ] Verify missing-Zellij guidance.
- [ ] Verify docs match actual installed behavior.

Tests:

- [ ] Full Rust test suite.
- [ ] Plugin test suite.
- [ ] Install dry-run.
- [ ] Attached terminal smoke test.
- [ ] README command smoke where practical.

## Risks

- If NoMux becomes too thin, it may feel like a config preset rather than an
  app.
- If NoMux keeps too much custom UI, it will keep fighting Zellij and breaking
  in terminals.
- If docs hide Zellij too much, the project looks misleading.
- If docs lead with Zellij too strongly, beginners may feel they need to learn
  two tools.
- If NoMux hides Zellij too much, Zellij users/maintainers may reasonably see
  it as misleading repackaging.
- If NoMux introduces new terms such as project/profile too early, beginners
  must learn two abstractions instead of one.

The balance is:

- main pitch: beginner-friendly terminal sessions,
- supporting truth: powered by Zellij,
- implementation: prefer native Zellij features,
- NoMux value: discoverability, setup, menu, safety, onboarding.

## Upstream And Trust Posture

NoMux should be explicit and respectful about Zellij:

- Use "powered by Zellij" or "built on Zellij" in supporting docs.
- Link to Zellij docs for native features.
- Do not obscure Zellij binary/version in doctor output.
- Do not vendor or auto-install Zellij silently.
- Consider upstreaming generic plugin improvements if they would help Zellij
  users broadly.

## Self-Review

- No placeholder sections remain.
- Scope is intentionally a rewrite plan, not a code patch.
- The spec removes the confusing project/workspace-first model.
- The spec keeps the menu because discoverability is still the likely value
  add.
- The spec explicitly avoids duplicating Zellij's advanced managers.
- The install direction is conservative: one NoMux command, no silent backend
  install without an explicit option.
- The spec now requires a Zellij capability scrape before implementation.
- The spec now has explicit feature retention rules, so custom UI cannot
  survive just because it already exists.
