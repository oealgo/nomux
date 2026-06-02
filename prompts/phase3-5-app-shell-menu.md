# Phase 3.5 App Shell Menu Spec

## Purpose

NoMux should feel like a discoverable terminal application, not a terminal
multiplexer that still expects users to memorize unusual backend shortcuts.
This phase adds a compact app-shell UI around Zellij: a top menu for common
operations, a minimal bottom status strip, mouse support where reliable, and a
static fallback for terminals where the interactive plugin path is unavailable.

The goal is not to replace Zellij. The goal is to expose the important Zellij
and NoMux operations in plain language, with visible keyboard equivalents and
real mouse actions where the backend supports them.

## Product Direction

The default attached NoMux session should use two or three visual regions,
depending on terminal size and plugin support:

```text
 NoMux   Session   Pane   Tabs   Layout   Commands   Help
────────────────────────────────────────────────────────────────────────
 [normal terminal panes managed by Zellij]
────────────────────────────────────────────────────────────────────────
 os/dev  main  mouse:on   [Alt] Menu  [F1/?] Help  [F2] New  [F3] Split→  [F4] Split↓  [F10] Detach
```

Top row:

- persistent menu bar,
- mouse-clickable when the plugin is active,
- keyboard navigable with visible accelerators,
- compact enough to cost one terminal row.

Middle:

- ordinary Zellij terminal panes,
- no NoMux overlay unless a menu, palette, or confirmation is open,
- pane focus, border drag, and wheel scroll are handled by Zellij/native
  terminal behavior where supported.

Bottom row:

- status, menu-use hints, and the highest-frequency actions only,
- one row by default, two rows only when terminal width makes wrapping more
  usable than truncation,
- no large permanent shortcut block.

Small terminals may use a top-only mode:

```text
 NoMux  Session  Pane  Help        os/dev  [Alt] Menu  [F1/?] Help  [F10] Detach
```

In top-only mode, the bottom status strip is hidden to preserve pane space.

## Interaction Principles

- Every mouse action must have a visible keyboard equivalent.
- Every keyboard shortcut shown in the UI must work in the current mode.
- The basic menu operation shortcuts must remain visible somewhere on screen:
  explicit `Alt+<letter>` hints to open menus, arrows to move, Enter to run,
  and Esc to close.
- If the UI shows `[Alt] Menu`, that label means "use the visible Alt+letter
  menu accelerators"; bare Alt is not required because many terminals do not
  expose it reliably.
- Help must remain discoverable as `F1` and preferably `?`. If `?` cannot be
  bound reliably in the current Zellij mode, the UI must keep `F1 Help` visible
  and help text must explain the limitation.
- Static text must not look clickable.
- Plugin-rendered controls may look clickable because they receive mouse
  events.
- NoMux should show only state it can know reliably.
- The UI must degrade gracefully in SSH, nested multiplexers, small terminals,
  ASCII-only terminals, and `mouse = "disabled"`.
- The menu should use user language: "Split Right", "Attach Session", "Close
  Pane", not backend-specific action names.
- The app shell should not store or inspect terminal output.
- NoMux must not show `attached`, live mouse state, last-used timestamps, pane
  counts, or tab state unless those values come from reliable metadata, backend
  output, or plugin events.
- A user who remembers only "open the menu" or "press Help" must be able to
  recover all common operations.

## Menu Mode And Focus Behavior

NoMux must make menu focus predictable:

- opening the menu enters menu mode and temporarily captures menu keyboard
  navigation,
- `Esc` always closes the active menu/dropdown and returns focus to the
  previously focused terminal pane,
- clicking outside the plugin UI closes the menu where the backend can report
  that event; otherwise `Esc` remains the guaranteed exit,
- menu actions close the menu after dispatch unless they open a confirmation,
- confirmations are modal inside the NoMux control surface and require explicit
  confirm/cancel,
- normal shell typing must not be intercepted when no menu, palette, or
  confirmation is active,
- the bottom status strip must not steal focus during ordinary typing.

The plugin feasibility spike must prove these rules before broad menu work
starts.

## Menu Structure

### Session

Common session lifecycle operations:

- Attach/reconnect,
- New session,
- Detach current session,
- Rename session,
- Kill session,
- Recent sessions,
- Session lobby.

Safety rules:

- Killing a session must require confirmation.
- Detach should remain visible as `F10`.
- Attach/reconnect should prefer human-readable session names and project paths.

### Pane

Focused-pane operations:

- New shell,
- Split right,
- Split down,
- Side by side,
- Stacked,
- 2x2 grid,
- Close pane,
- Rename pane,
- Zoom/unzoom,
- Focus next,
- Focus previous,
- Move focus left/right/up/down,
- Resize pane,
- Toggle floating/embed where supported,
- Rebalance/equalize panes if Zellij exposes a reliable action.

Safety rules:

- Close pane keeps the existing safety confirmation path.
- NoMux must not claim foreground-process awareness unless the backend exposes
  it reliably.
- Resize actions should be grouped as clear directions instead of exposing raw
  backend syntax.
- "Collapse" is ambiguous. In NoMux help, distinguish:
  - "Zoom" means temporarily make one pane fill the tab.
  - "Close" means remove a pane.
  - "Rebalance" means make panes more even if supported.

### Tabs

Zellij tabs should be first-class because users expect tabs in a discoverable
app shell:

- New tab,
- Rename tab,
- Close tab,
- Next tab,
- Previous tab,
- Move tab left/right,
- Go to tab by name or number,
- Tab list.

If a user says "tables" in this context, treat it as likely "tabs" unless they
explicitly mean tabular data.

### Layout

Workspace layouts and pane presets:

- Simple,
- 2x1,
- 1x2,
- 2x2,
- Dev,
- Grid,
- Monitor,
- Saved pane presets,
- Layout preview,
- Switch layout.

Later, if technically reliable:

- Save current layout,
- Restore saved layout,
- Project-specific layout menu entries.

### Commands

Project commands and user-defined actions:

- Run command in new pane,
- Saved commands,
- Recent commands,
- Add saved command,
- Remove saved command,
- Project workflows.

Future extension:

- Saved prompts,
- Agent prompts,
- Project-specific prompt templates,
- User-defined menu entries.

Constraints:

- User-defined commands must remain explicit and inspectable.
- No command should run merely by hovering or opening a menu.
- Destructive commands require confirmation.
- Saved prompts and user-defined menu entries are later extensions. They should
  not block the first clickable-menu release.

### Help

Discoverability and recovery:

- Keyboard shortcuts,
- Mouse and copy behavior,
- Toggle mouse mode,
- Toggle compact/full status bar,
- Toggle pane borders,
- Open command palette,
- How to split panes,
- How to close panes,
- How to attach/reconnect,
- What is focused,
- Troubleshooting,
- Doctor diagnostics.

The help menu should make recovery easy for users who forget everything except
that NoMux is visible on screen.

## Session Lobby And Reconnect

Session reconnect must be a first-class menu flow, not only a startup command.

The session picker should be available from:

- `nomux` before attaching,
- `Session -> Attach / Switch...` inside a running workspace,
- the command palette.

Target shape:

```text
NoMux Sessions

  Name        Project                     State       Last used
> os          ~/Dropbox/projects/os        attached    just now
  nomux       ~/Dropbox/projects/nomux     detached    12m ago
  api         ~/work/api                   detached    2h ago
  scratch     ~/tmp                        unknown     unknown

[Enter] Attach   [N] New   [R] Rename   [K] Kill...   [D] Doctor   [Esc] Back
```

Defaults:

- `nomux` with no arguments opens the session lobby when existing sessions are
  present,
- if exactly one detached session clearly matches the current directory, it is
  selected first,
- new session names default to the project directory name,
- duplicate names receive a numeric suffix,
- detached sessions sort above stale or unknown sessions,
- attached sessions remain visible only when NoMux can reliably identify that
  state; otherwise show the known backend state such as `running` or `unknown`,
- last-used is shown only after metadata timestamps are updated reliably;
  otherwise show `unknown` or omit the column,
- killing a session requires confirmation,
- attaching is one Enter press or one click from the picker.

## Mouse Model

NoMux has three mouse layers:

1. Backend-native mouse:
   - click panes to focus,
   - drag pane borders to resize,
   - wheel scroll where Zellij and the focused program support it.

2. Plugin menu mouse:
   - click top menu labels,
   - click dropdown actions,
   - click bottom action chips,
   - click confirmation buttons in plugin-rendered popups.

3. Fallback/no mouse:
   - keyboard shortcuts and menus remain complete,
   - `F12` remains the visible recovery path for toggling mouse mode,
   - static bars do not imply clickability.

The plugin should receive mouse events only inside its own UI regions. Ordinary
terminal pane interaction remains Zellij's responsibility.

## Keyboard Model

The app shell should support:

- `Alt+S`: Session,
- `Alt+P`: Pane,
- `Alt+T`: Tabs,
- `Alt+L`: Layout,
- `Alt+C`: Commands,
- `Alt+H` or `F1`: Help,
- arrow keys inside menus,
- Enter to activate,
- Esc to close,
- `/` or another visible command to search actions.

Existing high-frequency keys remain:

- `F2`: new pane,
- `F3`: split right,
- `F4`: split down,
- `F6`: close pane,
- `F7`: focus next,
- `F8`: zoom,
- `F9`: layouts,
- `F10`: detach,
- `F12`: mouse mode.

If a function key is unavailable in a terminal, the top menu and command palette
must still expose the same action.

## Resize Behavior

The app-shell plugin should render from the actual size Zellij gives it.

Expected behavior:

- top menu recomputes visible labels on resize,
- bottom status recomputes visible status/actions on resize,
- dropdowns clamp to available rows and columns,
- narrow terminals collapse menus to a compact label such as:

```text
 NoMux  Menu  Help
```

and bottom status to:

```text
 os/dev  [Alt] Menu  [F1/?] Help  [F10] Detach
```

The current static action bar should also improve independently:

- stop hardcoding `--width 80`,
- detect pane width,
- redraw on terminal resize where possible,
- use the static fallback style only when no plugin is active.

## Visual Design

Use terminal-native graphics and ANSI styling, not decorative UI that wastes
space.

Recommended style:

- one-row top menu with clear selected state,
- dropdowns with bordered boxes,
- keycaps rendered as reversed or high-contrast labels,
- destructive actions visually distinct,
- muted status text for context,
- compact separators,
- ASCII fallback for all box drawing and arrows.

Avoid:

- large permanent shortcut panels,
- buttons that look clickable in static fallback mode,
- color-only meaning,
- fake status such as process health or AI activity that NoMux cannot verify,
- menus so large that they cover most panes for common actions.

## Architecture

Phase 3.5 should have two surfaces.

### Static Fallback Surface

Rust CLI-rendered bar:

- improved visual formatting,
- dynamic width detection,
- resize-aware redraw where feasible,
- no mouse-clickable appearance,
- used when plugin mode is unavailable or disabled.

### Plugin App-Shell Surface

Small Zellij plugin:

- renders top menu and bottom status,
- receives mouse and keyboard events inside plugin UI,
- dispatches existing NoMux/Zellij actions,
- opens dropdowns, confirmations, and compact help panels,
- rerenders on size changes,
- does not store or inspect terminal output.

The plugin should be a control surface only. It must not become a daemon,
session database, telemetry collector, or second backend.

Plugin mode must not become the default until packaging is solved. A one-command
NoMux install must still produce a useful fallback UI even when the plugin
artifact is absent, unsupported, or disabled.

## Feasibility Evidence

Quick local probe on 2026-06-02 with Zellij 0.43.1:

- `zellij setup --dump-layout default` shows the built-in default layout already
  uses a one-row top plugin pane (`tab-bar`), a normal terminal pane, and a
  one-row bottom plugin pane (`status-bar`).
- `zellij setup --dump-plugins` provides built-in `tab-bar`, `status-bar`,
  `compact-bar`, `session-manager`, `plugin-manager`, and `about` WASM plugins.
- A throwaway layout with top `zellij:tab-bar`, normal split panes, and bottom
  `zellij:status-bar` launched successfully in a bounded PTY using
  `zellij --new-session-with-layout`.
- During that launch, Zellij rendered a floating `about` plugin over the normal
  panes, which suggests floating plugin overlays are viable enough for the
  next spike to test dropdown/menu placement directly.

This evidence does not prove custom NoMux click handling yet. The next spike
still must build the minimal custom plugin and test mouse events, keyboard
focus return, and real dropdown placement in an attached human terminal.

## Implementation Phases

### Phase 3.5A: Static Bar Polish

Goal: make today's fallback bar compact, readable, and responsive.

Checklist:

- [ ] Replace hardcoded action-bar width with detected pane width.
- [ ] Add one-row and two-row styled variants.
- [ ] Add keycap-style formatting for keyboard-only fallback.
- [ ] Keep `[Alt] Menu`, `[F1/?] Help`, and `[F10] Detach` visible in the
      narrow fallback.
- [ ] Reduce persistent fallback pane height from `size=8` to `size=2` or
      `size=3`.
- [ ] Add narrow-terminal fallbacks.
- [ ] Add tests for width selection and label degradation.

Exit gate: the non-plugin UI no longer wastes large bottom space and remains
honest about not being clickable.

### Phase 3.5B: Plugin Feasibility Spike

Goal: prove a tiny Zellij plugin can render a top menu and handle one click.

Checklist:

- [ ] Build a minimal plugin pane that renders one top row.
- [ ] Confirm plugin receives mouse click events inside the plugin pane.
- [ ] Confirm plugin receives resize dimensions.
- [ ] Dispatch one harmless action, such as opening help or focusing next pane.
- [ ] Prove menu-mode focus behavior: open menu, navigate by keyboard, activate
      item, cancel with Esc, and return to shell typing.
- [ ] Test layout placement:
      - top plugin pane plus ordinary terminal panes,
      - bottom plugin/status pane plus ordinary terminal panes,
      - one plugin pane controlling both top and bottom if possible,
      - two plugin panes if one cannot render both regions cleanly,
      - floating dropdown overlay over terminal panes,
      - fallback static bar when plugin placement is not acceptable.
- [ ] Validate behavior with mouse enabled and disabled.
- [ ] Document install, default enablement, and fallback behavior.
- [ ] Decide whether plugin mode can ship in the one-command installer or must
      remain opt-in while fallback stays default.

Exit gate: one menu item is clickable and keyboard-accessible in a real attached
Zellij session, the team knows whether top-only, bottom-only, top+bottom, or
floating overlay placement is technically acceptable, and plugin packaging does
not weaken the one-command install story.

### Phase 3.5C: Top Menu MVP

Goal: ship the discoverable top menu for common actions.

Checklist:

- [ ] Implement top menu categories:
      Session, Pane, Tabs, Layout, Commands, Help.
- [ ] Add keyboard navigation.
- [ ] Add mouse click navigation.
- [ ] Add dropdown rendering.
- [ ] Wire menu entries only to already-supported actions.
- [ ] Add confirmation UI for destructive actions.
- [ ] Keep the command palette reachable from menu and keyboard.
- [ ] Keep menu-use hints visible in the bottom strip or top-only status area.

Exit gate: a new user can discover split, close, zoom, tabs, layouts, attach,
detach, and help without reading documentation.

### Phase 3.5D: Bottom Status Strip

Goal: show useful context without wasting space.

Checklist:

- [ ] Show session/workspace name.
- [ ] Show tab name or active tab index when available.
- [ ] Show pane count only when reliable.
- [ ] Show mouse mode when configured or toggled state is known.
- [ ] Show menu-use hints and the highest-frequency actions within available
      width.
- [ ] Fall back to Help and Detach on narrow terminals.
- [ ] Allow top-only mode when preserving pane space matters more than status.

Exit gate: bottom status helps orientation but never dominates terminal space.

### Phase 3.5E: Session Picker MVP

Goal: make session reconnect and switching elegant from startup and from inside
the app shell.

Checklist:

- [ ] Show session picker before attach when existing sessions are present.
- [ ] Add `Session -> Attach / Switch...` entry.
- [ ] Show name, project path, known state, and last-used metadata only when
      timestamp updates are reliable.
- [ ] Sort obvious reconnect targets first.
- [ ] Support keyboard and mouse attach.
- [ ] Confirm kill session.
- [ ] Keep stale/unknown state visible instead of hiding uncertainty.

Exit gate: reconnecting to a previous NoMux session is discoverable and takes
one selection, not remembered commands.

### Phase 3.5F: User-Defined Menu Entries

Goal: allow project/user commands and prompts to become discoverable menu
items.

Checklist:

- [ ] Add config schema for user-defined menu entries.
- [ ] Support saved commands under Commands.
- [ ] Support saved prompts under Commands or a future Prompts submenu.
- [ ] Require explicit labels and commands.
- [ ] Require confirmation metadata for destructive entries.
- [ ] Validate config and show errors in `nomux doctor`.

Exit gate: users can add their own workflows without editing Zellij config or
learning backend shortcuts.

## Tests And Validation

Automated tests:

- render width degradation,
- ASCII fallback,
- action label consistency,
- menu shortcut visibility in narrow and wide renderings,
- menu mode focus-state transitions,
- session picker sorting and default selection,
- config parsing for user-defined menu entries,
- destructive-action confirmation metadata,
- snapshot tests for help text and menu labels,
- plugin action dispatch unit tests where the plugin framework allows it.

Manual validation:

- large terminal,
- 80-column terminal,
- very narrow terminal,
- SSH session,
- nested multiplexer,
- mouse enabled,
- mouse disabled,
- copy text with mouse mode enabled,
- copy text after `F12`,
- click top menu,
- click bottom action,
- keyboard-only menu navigation,
- session attach/switch from the menu,
- full-screen apps such as `nvim` and `less`.

## Open Technical Questions

These questions must be answered during the plugin feasibility spike, not by
guessing in product copy:

- Can the plugin remain visually integrated as a one-row top bar while normal
  panes keep most of the screen?
- Can the bottom status be plugin-rendered without causing awkward focus
  behavior?
- Which Zellij actions are available from plugin commands versus CLI commands?
- How reliably does mouse behavior work across common terminals and SSH?
- Can live mouse toggle state be known, or should NoMux show configured mouse
  mode only?
- Can dropdowns overlay terminal panes cleanly, or must they be constrained to
  the plugin pane?
- Is one plugin pane enough for top menu plus bottom status, or does Zellij
  require two plugin panes?

## Success Criteria

Phase 3.5 succeeds when:

- a first-time user can split panes, switch focus, close panes, use tabs,
  change layouts, detach, and find help from visible UI;
- a returning user can see existing sessions and reconnect from startup or the
  Session menu;
- mouse users can click common NoMux controls when plugin mode is active;
- keyboard users can do the same actions without memorizing backend shortcuts;
- the terminal pane area remains the dominant part of the screen;
- fallback mode remains usable, honest, and compact;
- no terminal output, secrets, environment variables, or command output are
  captured or stored.
