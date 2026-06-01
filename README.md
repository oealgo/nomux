# NoMux

NoMux is a small Rust CLI for friendly terminal workspaces on top of Zellij.
The goal is to make common multiplexer operations discoverable without asking
users to memorize backend keybindings.

## Current Status

This is an early MVP. It can create, list, attach, kill, and clean up NoMux
workspaces, and it writes metadata under `NOMUX_HOME` or the platform data
directory. It uses `zellij` from `PATH`.

Known limitation: NoMux can show visible action help and can call several
Zellij pane actions, but Zellij detach is not yet exposed through a reliable
`zellij action` command. For now, detach with Zellij's default route:
`Ctrl-o` then `d`.

## Install And Check

```bash
cargo build
cargo test
cargo run -- doctor
```

`nomux doctor` checks:

- Zellij availability and version,
- config parse status,
- metadata directory status,
- terminal capability signals such as `TERM`, `NO_COLOR`, SSH, tmux, and Zellij.

## Basic Use

```bash
nomux
nomux new [name]
nomux new --layout simple [name]
nomux attach [workspace]
nomux sessions
nomux start monitor --detach
nomux cleanup <workspace> --yes
nomux kill <workspace> --yes
nomux action help
```

Running `nomux` with no sessions shows the start path. With one running NoMux
workspace it reconnects. With multiple or stale/unmanaged workspaces it shows a
lobby-style list.

## Workspaces

NoMux stores one JSON metadata file per workspace. The workspace name is the
friendly name shown by `nomux sessions`; the backend session uses a stable
`nomux-<uuid>` name.

States shown by `nomux sessions`:

- `running`: metadata and backend session both exist,
- `stale`: metadata exists but the backend session is gone,
- `unmanaged`: a `nomux-*` backend session exists without NoMux metadata.

Remove stale metadata explicitly:

```bash
nomux cleanup <workspace> --yes
```

Stop a running workspace and remove its metadata:

```bash
nomux kill <workspace> --yes
```

Without `--yes`, destructive commands fail with confirmation guidance.

## Layouts

Built-in layouts are materialized into `NOMUX_HOME/layouts` before Zellij is
called:

- `simple`: shell pane plus a visible NoMux action-help pane,
- `monitor`: basic detached monitor workspace plus action-help pane.

`nomux start monitor --detach` creates a workspace named `monitor` and prints
the reconnect command.

## Config

NoMux reads `config.toml` from `NOMUX_HOME` or the platform data directory.
Missing config uses defaults.

Example:

```toml
[workspace]
default_layout = "simple"
show_help_bar = true
resume_last_session = false

[ui]
control_entry = "auto"
show_action_bar = true
mouse = "auto"
unicode = "auto"
```

Supported values:

- `control_entry`: `auto`, `function_key`, `prefix`,
- `mouse`: `auto`, `enabled`, `disabled`,
- `unicode`: `auto`, `enabled`, `ascii`.

Unknown keys and invalid values are rejected with the config path in the error.

## In-Session Actions

Use:

```bash
nomux action help
```

Available action commands:

```bash
nomux action new-shell
nomux action run -- <command> [args...]
nomux action split-right
nomux action split-down
nomux action rename <label>
nomux action close-pane --yes
nomux action detach
```

`action run` passes argv directly to the backend. It does not implicitly wrap
commands in `sh -lc`.

`action detach` is intentionally honest in this MVP: it reports unsupported
because Zellij 0.43.1 does not expose `detach` through `zellij action`.
Use `Ctrl-o` then `d` in Zellij until NoMux ships a plugin-backed detach path.

## Development

```bash
cargo fmt --check
cargo test
```

For isolated local state during testing:

```bash
NOMUX_HOME=/tmp/nomux-dev cargo run -- sessions
```
