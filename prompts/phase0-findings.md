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
