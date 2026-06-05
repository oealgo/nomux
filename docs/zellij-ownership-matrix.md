# Zellij Ownership Matrix

Reviewed against Zellij: `zellij 0.44.3`
Review date: 2026-06-05

Official sources:

- Zellij 0.44 release: https://zellij.dev/news/remote-sessions-windows-cli/
- CLI actions: https://zellij.dev/documentation/cli-actions
- CLI control: https://zellij.dev/documentation/controlling-zellij-through-cli.html
- Session manager: https://zellij.dev/documentation/session-manager-alias.html
- Status bar: https://zellij.dev/documentation/status-bar-alias
- Plugin aliases: https://zellij.dev/documentation/plugin-aliases.html
- Layouts: https://zellij.dev/documentation/layouts.html

| Feature | Native Zellij entry point | Mouse-capable | Beginner discoverability | NoMux decision | Version notes |
|---|---|---:|---|---|---|
| Session manager | `zellij:session-manager`, `Ctrl o` then `w` | Partial | Medium | Wrap | Prefer native manager over custom workspace manager. |
| Layout manager | `Ctrl o` then `l`, layout manager plugin | Partial | Medium | Wrap | Zellij 0.44 adds layout manager; NoMux should not build an advanced layout UI. |
| Detach | `zellij action detach`, native keybindings | No | Medium | Wrap | Remove stale unsupported wording. |
| Switch session | `zellij action switch-session <name>` | No | Low | Wrap | Use for menu/session shortcuts where available. |
| Pane split/focus/resize | `new-pane`, `move-focus`, `resize`, `toggle-fullscreen` | Yes for native resize/focus | Medium | Wrap | NoMux may expose plain-language menu labels. |
| Tabs | native tab bar, `new-tab`, `go-to-next-tab`, `rename-tab`, `list-tabs` | Partial | Medium | Wrap | Native tab bar owns visibility. NoMux should not replace it. |
| Mouse resize/focus | native mouse mode | Yes | Medium | Native | NoMux config/doctor may help, but Zellij owns behavior. |
| Watch/share/read-only | `zellij watch`, web/share flows | No | Low | Link/wrap later | Not MVP menu unless clearly useful. |
| NoMux menu | app-shell plugin, `Alt+M`, click hotspots | Yes when plugin active | High | NoMux-owned | Only as thin guide/wrapper. |
| NoMux metadata | local metadata files | No | N/A | Remove/demote | Keep only for friendly names, last-used, cleanup, migration. |

## Implementation Rules

- Prefer native Zellij managers and actions when they exist.
- Use NoMux labels and confirmations only to make native actions easier and
  safer to discover.
- Do not keep a custom NoMux manager as the primary path when Zellij has a
  native manager for the same workflow.
- If local Zellij syntax differs from this matrix, update this file before
  implementing wrappers.
