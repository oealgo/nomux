# Phase 0 Findings

## Backend/session

- Zellij version: `zellij 0.43.1`
- Zellij binary: `/home/os/.local/bin/zellij`
- Existing sessions before validation: `flexbt_intraday`, `flexbt`, `rbx_intraday`, `rbx` appeared as exited/resurrectable sessions.
- `nomux new --layout layouts/simple.kdl --detach phase0-manual`: current scaffold only prints the parsed command and does not yet create a backend session.
- `zellij --session phase0-nomux-daemon-test --layout layouts/simple.kdl --daemonize`: failed because `--daemonize` is not a valid Zellij 0.43.1 flag.
- Working detached/background create command with layout: `zellij --layout layouts/simple.kdl attach --create-background phase0-nomux-bg-test`.
- Working detached/background create command without layout: `zellij attach --create-background phase0-nomux-bg-nolayout-test`.
- Test sessions were removed with `zellij kill-session phase0-nomux-bg-test` and `zellij kill-session phase0-nomux-bg-nolayout-test`.
- Session list visibility: `zellij list-sessions` prints names and status text, with ANSI color. Current parser takes the first whitespace token and marks `attached: None`.
- Attached/detached state visibility: not reliably parsed yet. Zellij output includes human status text, but the MVP should treat attached state as unknown until a robust parser or API path is proven.
- Pane count visibility: not proven in Phase 0A.
- Metadata stale-state approach: metadata/backend existence reconciliation is implemented in `src/metadata.rs`; backend existence will initially be derived from `list_sessions`.
- Blockers: original plan's `--daemonize` assumption was wrong for installed Zellij. Adapter was updated to use `attach --create-background` for detached creation.

## In-session control entry candidates

Current Codex validation environment:

- `TERM=dumb`
- `NO_COLOR=1`
- `SHELL=/bin/bash`
- No `TMUX`, `ZELLIJ`, or `SSH_*` environment variables were present.
- This environment is not a reliable interactive terminal for proving key chords, function keys, mouse behavior, or full-screen TUI compatibility.

Candidate A: function key such as F1/F2

- Works in local terminal: not validated in Codex non-interactive environment.
- Works over SSH: not validated in Codex non-interactive environment.
- Works inside tmux: not validated.
- Works inside Zellij: not validated.
- Conflicts with shell/editor: likely low for printable typing, but function key handling varies by terminal.
- Discoverability: good if shown as `NoMux`/`F1 actions` in the action bar.
- Decision: keep as a candidate for interactive validation.

Candidate B: control chord such as Ctrl-Space

- Works in local terminal: not validated.
- Works over SSH: not validated.
- Works inside tmux: not validated.
- Works inside Zellij: not validated.
- Conflicts with shell/editor: possible conflicts with editor/terminal bindings; must be configurable.
- Discoverability: weaker than a function key unless the action bar is visible.
- Decision: keep as a candidate, not a hardcoded default yet.

Candidate C: configurable prefix sequence

- Works in local terminal: design-level candidate; not validated.
- Works over SSH: likely strongest fallback if chosen carefully.
- Works inside tmux: conflict risk if it resembles tmux prefix; must detect parent mux and warn.
- Works inside Zellij: conflict risk; must detect parent mux and warn.
- Conflicts with shell/editor: lower if it is a deliberate prefix mode rather than global printable letters.
- Discoverability: good if action bar always shows the current configured entry.
- Decision: preferred product model for MVP: `control_entry = "auto"` with visible fallback and user override.

Candidate D: mouse/action-bar click

- Works in local terminal: not validated.
- Works over SSH: terminal-dependent.
- Works inside tmux/Zellij: terminal-dependent.
- Conflicts with shell/editor: low, but mouse modes in terminal apps can conflict.
- Discoverability: high when available.
- Decision: optional enhancement, never required.

Zellij action support discovered:

- `zellij action new-pane --direction right` can open/split panes from inside a session.
- `zellij action new-pane --direction down` can split downward.
- `zellij action close-pane` can close the focused pane.
- `zellij action rename-pane <NAME>` can rename the focused pane.
- `zellij action toggle-fullscreen` can support later zoom/unzoom.
- `zellij action move-focus <direction>` can support later pane switching.

Open question:

- Zellij `action` commands appear designed for the current session/client context. Phase 0B must still prove how NoMux will invoke these actions from a visible in-session control layer without relying on hidden backend shortcuts.
