# SSH And Interactive Terminal Validation

Use this checklist after `scripts/manual/phase0_validation.sh` passes.

Record:

- date,
- OS and terminal,
- SSH client/server details if applicable,
- `zellij --version`,
- `nomux version`,
- any confusing copy or unexpected behavior.

Use an isolated home for each run:

```bash
export NOMUX_HOME="$(mktemp -d)"
cargo build
```

## Local Attached Terminal

```bash
target/debug/nomux new --layout simple local-check
```

Validate inside the attached workspace:

- Type ordinary shell text and confirm NoMux does not capture printable keys.
- Confirm the visible action help or action bar is present.
- Press `F2`; confirm a new shell pane opens.
- Press `F3`; confirm a right split opens.
- Press `F4`; confirm a down split opens.
- Press `F5`; confirm pane rename mode is entered.
- Press `F7`; confirm focus moves to the next pane.
- Press `F8`; confirm zoom toggles.
- Press `F10`; confirm the client detaches and the workspace remains running.

Reconnect:

```bash
target/debug/nomux
target/debug/nomux sessions
target/debug/nomux kill local-check --yes
```

## Full-Screen Pane Programs

Create a workspace:

```bash
target/debug/nomux new --layout simple program-check
```

Inside panes, run each available program and verify NoMux controls remain
discoverable after exiting:

- `nvim` or `vim`,
- `less README.md`,
- `htop` or `top`,
- `python3` or `node`,
- an AI/agent CLI if available.

Detach and cleanup:

```bash
target/debug/nomux kill program-check --yes
```

## SSH Session

From a local terminal:

```bash
ssh <host>
cd <nomux-repo>
export NOMUX_HOME="$(mktemp -d)"
cargo build
target/debug/nomux doctor
target/debug/nomux new --layout simple ssh-check
```

Validate:

- ordinary typing goes to the active pane,
- `F2`, `F3`, `F4`, `F7`, `F8`, and `F10` work or the terminal limitation is
  clearly documented,
- closing the SSH client leaves the backend session running,
- reconnecting over SSH and running `target/debug/nomux` finds the workspace.

Cleanup:

```bash
target/debug/nomux kill ssh-check --yes
rm -rf "$NOMUX_HOME"
```

## Nested Mux

Run these separately when available:

```bash
tmux
target/debug/nomux doctor
target/debug/nomux new --layout simple tmux-check
```

```bash
zellij
target/debug/nomux doctor
target/debug/nomux new --layout simple zellij-check
```

Validate:

- `doctor` reports the nested environment signals,
- the preferred control path remains visible,
- NoMux does not ask users to run raw Zellij commands for normal workflows.

Cleanup each workspace with:

```bash
target/debug/nomux kill <workspace> --yes
```

## Result

Add results to `docs/validation-log.md`. If any F-key or nested terminal behavior
fails, document the terminal/backend combination and update the supported scope
before claiming MVP or release quality.
