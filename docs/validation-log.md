# Validation Log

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
Tip: Press NoMux for actions. For Zellij detach today: Ctrl-o then d.
monitor running /tmp/.../layouts/monitor.kdl nomux-...
Killed workspace monitor
No NoMux workspaces found.
```

Finding:

- Initial run falsely showed the new monitor workspace as `stale`.
- Cause: `zellij list-sessions` colorizes session names with ANSI escape codes.
- Fix: NoMux now strips ANSI escape sequences before parsing session names.
- Regression coverage: `tests/zellij_parse.rs`.

Remaining manual validation:

- Interactive attach/detach flow in a real terminal.
- SSH terminal.
- Existing tmux session.
- Existing Zellij session.
- Full-screen pane programs (`nvim`, `less`, `htop`, REPL).
