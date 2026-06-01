# NoMux Daemon Decision

Date: 2026-06-01

## Decision

Do not implement a local daemon now.

Current Phase 0 through Phase 3 requirements are met by:

- NoMux-owned metadata files,
- direct Zellij backend queries,
- generated Zellij config/keybindings,
- explicit CLI commands for sessions, actions, layouts, saved commands, pane
  presets, and palette discovery.

The remaining known gaps are manual validation gaps: SSH terminals, small
terminals, nested mux behavior, physical F-key behavior, and interactive pane
programs. A daemon would not prove or fix those gaps by itself.

## Evidence

Metadata plus backend queries currently cover the core product promises:

- `nomux` can decide whether to show a start path, attach a single running
  workspace, or show a lobby.
- `nomux sessions` reconciles NoMux metadata with backend sessions and names
  running, stale, and unmanaged states.
- `nomux cleanup <workspace> --yes` handles stale metadata after external
  backend kills.
- Built-in layouts and generated Zellij config provide the visible action path.
- `nomux doctor` reports backend, config, metadata, and terminal capability
  signals without a resident process.
- Phase 2 and Phase 3 workflow features store only local config/history
  metadata and dispatch through explicit user commands.

Known daemon-shaped ideas are not yet proven needs:

- Activity timestamps: useful, but the spec says not to fake recent activity
  unless reliably known. The current product can omit them.
- Better pane/process status: useful, but current Zellij CLI does not expose
  enough focused-process state. A daemon would need a proven backend event/API
  path before it could improve this truthfully.
- Notifications: not required for local reconnect, pane control, or discoverable
  operation.
- Local web/mobile bridge: explicitly later than terminal-native validation.
- Sync preparation: belongs to Phase 5 only after local core validation.

## Privacy Boundaries For Any Future Daemon

A future daemon must preserve these limits:

- No terminal output capture.
- No command output capture.
- No environment-variable capture.
- No project file indexing by default.
- No telemetry by default.
- No network access unless the user explicitly enables a feature that requires
  it.
- Stored state must be inspectable local metadata.

## Future Trigger Conditions

Reconsider a daemon only if at least one of these is true and cannot be solved
with metadata plus backend queries:

- A backend event stream or stable API can provide reliable pane/process/activity
  state without terminal-output capture.
- Users need notifications for long-running work and the notification state can
  be derived without inspecting sensitive output.
- A local web or companion UI is approved after terminal-native validation.
- Sync is explicitly designed for Phase 5 with opt-in, inspectable state.

## Start, Stop, And Failure Requirements For Any Future Daemon

If a daemon is later justified, it must have:

- explicit install/start/stop commands,
- a visible `doctor` section showing whether it is installed and running,
- no requirement for the daemon to use the local CLI core,
- graceful degradation when absent or stopped,
- documented uninstall behavior,
- a small scope: event collection and local status serving only.

## Current Phase 4 Status

Phase 4 exits with no daemon. The correct next work is manual terminal
validation, not resident background infrastructure.
