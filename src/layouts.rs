use crate::{
    config::MouseMode,
    metadata::{PaneKind, PaneMetadata},
    paths::NomuxPaths,
};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltinLayout {
    pub name: &'static str,
    pub description: &'static str,
    pub contents: &'static str,
    pub panes: &'static [BuiltinPane],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltinPane {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: PaneKind,
    pub command: Option<&'static str>,
}

pub const BUILTIN_LAYOUTS: &[BuiltinLayout] = &[
    BuiltinLayout {
        name: "simple",
        description: "shell plus NoMux action help",
        contents: include_str!("../layouts/simple.kdl"),
        panes: &[
            BuiltinPane {
                id: "pane-shell",
                label: "shell",
                kind: PaneKind::Shell,
                command: None,
            },
            BuiltinPane {
                id: "pane-actions",
                label: "actions",
                kind: PaneKind::Command,
                command: None,
            },
        ],
    },
    BuiltinLayout {
        name: "default",
        description: "shell with server and tests panes",
        contents: include_str!("../layouts/default.kdl"),
        panes: &[
            BuiltinPane {
                id: "pane-shell",
                label: "shell",
                kind: PaneKind::Shell,
                command: None,
            },
            BuiltinPane {
                id: "pane-server",
                label: "server",
                kind: PaneKind::Command,
                command: None,
            },
            BuiltinPane {
                id: "pane-tests",
                label: "tests",
                kind: PaneKind::Command,
                command: None,
            },
            BuiltinPane {
                id: "pane-actions",
                label: "actions",
                kind: PaneKind::Command,
                command: None,
            },
        ],
    },
    BuiltinLayout {
        name: "dev",
        description: "editor/shell with server and tests panes",
        contents: include_str!("../layouts/dev.kdl"),
        panes: &[
            BuiltinPane {
                id: "pane-editor",
                label: "editor",
                kind: PaneKind::Shell,
                command: None,
            },
            BuiltinPane {
                id: "pane-server",
                label: "server",
                kind: PaneKind::Command,
                command: None,
            },
            BuiltinPane {
                id: "pane-tests",
                label: "tests",
                kind: PaneKind::Command,
                command: None,
            },
            BuiltinPane {
                id: "pane-actions",
                label: "actions",
                kind: PaneKind::Command,
                command: None,
            },
        ],
    },
    BuiltinLayout {
        name: "monitor",
        description: "detached monitor workspace",
        contents: include_str!("../layouts/monitor.kdl"),
        panes: &[
            BuiltinPane {
                id: "pane-monitor",
                label: "monitor",
                kind: PaneKind::Command,
                command: Some("while true; do date; sleep 60; done"),
            },
            BuiltinPane {
                id: "pane-actions",
                label: "actions",
                kind: PaneKind::Command,
                command: None,
            },
        ],
    },
    BuiltinLayout {
        name: "grid",
        description: "four shell panes",
        contents: include_str!("../layouts/grid.kdl"),
        panes: &[
            BuiltinPane {
                id: "pane-shell-a",
                label: "shell-a",
                kind: PaneKind::Shell,
                command: None,
            },
            BuiltinPane {
                id: "pane-shell-b",
                label: "shell-b",
                kind: PaneKind::Shell,
                command: None,
            },
            BuiltinPane {
                id: "pane-shell-c",
                label: "shell-c",
                kind: PaneKind::Shell,
                command: None,
            },
            BuiltinPane {
                id: "pane-shell-d",
                label: "shell-d",
                kind: PaneKind::Shell,
                command: None,
            },
            BuiltinPane {
                id: "pane-actions",
                label: "actions",
                kind: PaneKind::Command,
                command: None,
            },
        ],
    },
];

pub const NOMUX_ZELLIJ_CONFIG: &str = r#"keybinds {
    shared_except "locked" {
        bind "F1" {
            Run "nomux" "action" "help" {
                floating true
                width "80%"
                height "70%"
                name "NoMux Help"
            }
        }
        bind "F2" { NewPane; }
        bind "F3" { NewPane "Right"; }
        bind "F4" { NewPane "Down"; }
        bind "F5" { SwitchToMode "RenamePane"; PaneNameInput 0; }
        bind "F6" { CloseFocus; }
        bind "F7" { FocusNextPane; }
        bind "F8" { ToggleFocusFullscreen; }
        bind "Alt Left" { MoveFocus "Left"; }
        bind "Alt Right" { MoveFocus "Right"; }
        bind "Alt Up" { MoveFocus "Up"; }
        bind "Alt Down" { MoveFocus "Down"; }
        bind "F10" { Detach; }
    }
}
"#;

const QUICK_ACTION_BAR: &str = r#"if command -v nomux >/dev/null 2>&1; then nomux action bar --width 80; else printf '%s\n' 'NoMux: F2 New Pane | F3 Split Right | F4 Split Down | F7 Focus Next | F10 Leave' 'Run nomux action help for details.'; fi; tail -f /dev/null"#;

const QUICK_2X1_LAYOUT: &str = r#"layout {
    pane split_direction="vertical" {
        pane name="left"
        pane name="right"
    }
    pane size=8 borderless=true command="sh" {
        args "-lc" "__NOMUX_ACTION_BAR__"
    }
}
"#;

const QUICK_1X2_LAYOUT: &str = r#"layout {
    pane split_direction="horizontal" {
        pane name="top"
        pane name="bottom"
    }
    pane size=8 borderless=true command="sh" {
        args "-lc" "__NOMUX_ACTION_BAR__"
    }
}
"#;

const QUICK_2X2_LAYOUT: &str = r#"layout {
    pane split_direction="vertical" {
        pane split_direction="horizontal" {
            pane name="top-left"
            pane name="bottom-left"
        }
        pane split_direction="horizontal" {
            pane name="top-right"
            pane name="bottom-right"
        }
    }
    pane size=8 borderless=true command="sh" {
        args "-lc" "__NOMUX_ACTION_BAR__"
    }
}
"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickLayoutPaths {
    pub side_by_side: PathBuf,
    pub stacked: PathBuf,
    pub grid: PathBuf,
}

pub fn materialize_builtin_layout(paths: &NomuxPaths, name: &str) -> anyhow::Result<PathBuf> {
    let layout = builtin_layout(name)?;

    let layout_dir = paths.home_dir.join("layouts");
    std::fs::create_dir_all(&layout_dir)?;
    let layout_path = layout_dir.join(format!("{name}.kdl"));
    std::fs::write(&layout_path, layout.contents)?;
    Ok(layout_path)
}

pub fn materialize_quick_layouts(paths: &NomuxPaths) -> anyhow::Result<QuickLayoutPaths> {
    let layout_dir = paths.home_dir.join("layouts");
    std::fs::create_dir_all(&layout_dir)?;

    let side_by_side = layout_dir.join("quick-2x1.kdl");
    let stacked = layout_dir.join("quick-1x2.kdl");
    let grid = layout_dir.join("quick-2x2.kdl");

    std::fs::write(&side_by_side, quick_layout(QUICK_2X1_LAYOUT))?;
    std::fs::write(&stacked, quick_layout(QUICK_1X2_LAYOUT))?;
    std::fs::write(&grid, quick_layout(QUICK_2X2_LAYOUT))?;

    Ok(QuickLayoutPaths {
        side_by_side,
        stacked,
        grid,
    })
}

pub fn quick_layout_path(paths: &NomuxPaths, shape: &str) -> anyhow::Result<PathBuf> {
    let quick = materialize_quick_layouts(paths)?;
    match shape {
        "2x1" => Ok(quick.side_by_side),
        "1x2" => Ok(quick.stacked),
        "2x2" => Ok(quick.grid),
        other => anyhow::bail!("unknown quick layout '{other}'; expected 2x1, 1x2, or 2x2"),
    }
}

pub fn builtin_layout(name: &str) -> anyhow::Result<&'static BuiltinLayout> {
    BUILTIN_LAYOUTS
        .iter()
        .find(|layout| layout.name == name)
        .ok_or_else(|| anyhow::anyhow!("unknown built-in layout '{name}'"))
}

pub fn builtin_layout_panes(name: &str) -> Option<Vec<PaneMetadata>> {
    let layout = BUILTIN_LAYOUTS.iter().find(|layout| layout.name == name)?;
    Some(
        layout
            .panes
            .iter()
            .map(|pane| PaneMetadata {
                id: pane.id.to_string(),
                label: pane.label.to_string(),
                kind: pane.kind.clone(),
                command: pane.command.map(ToString::to_string),
            })
            .collect(),
    )
}

pub fn resolve_layout_reference(paths: &NomuxPaths, layout: &str) -> anyhow::Result<String> {
    if BUILTIN_LAYOUTS.iter().any(|builtin| builtin.name == layout) {
        Ok(materialize_builtin_layout(paths, layout)?
            .display()
            .to_string())
    } else {
        Ok(layout.to_string())
    }
}

pub fn materialize_zellij_config(paths: &NomuxPaths, mouse: MouseMode) -> anyhow::Result<PathBuf> {
    let quick = materialize_quick_layouts(paths)?;
    let config_dir = paths.home_dir.join("zellij");
    std::fs::create_dir_all(&config_dir)?;
    let config_path = config_dir.join("config.kdl");
    std::fs::write(&config_path, zellij_config(&quick, mouse))?;
    Ok(config_path)
}

fn zellij_config(quick: &QuickLayoutPaths, mouse: MouseMode) -> String {
    let side_by_side = kdl_string(&quick.side_by_side);
    let stacked = kdl_string(&quick.stacked);
    let grid = kdl_string(&quick.grid);
    let mouse_mode = zellij_mouse_value(mouse);

    format!(
        r#"mouse_mode {mouse_mode}

keybinds {{
    shared_except "locked" {{
        bind "F1" {{
            Run "nomux" "action" "help" {{
                floating true
                width "80%"
                height "70%"
                name "NoMux Help"
            }}
        }}
        bind "F2" {{ NewPane; }}
        bind "F3" {{ NewPane "Right"; }}
        bind "F4" {{ NewPane "Down"; }}
        bind "F5" {{ SwitchToMode "RenamePane"; PaneNameInput 0; }}
        bind "F6" {{ CloseFocus; }}
        bind "F7" {{ FocusNextPane; }}
        bind "F8" {{ ToggleFocusFullscreen; }}
        bind "F12" {{ ToggleMouseMode; }}
        bind "F9" {{
            Run "nomux" "action" "layouts" {{
                floating true
                width "52%"
                height "45%"
                name "NoMux Layouts"
            }}
        }}
        bind "Alt Left" {{ MoveFocus "Left"; }}
        bind "Alt Right" {{ MoveFocus "Right"; }}
        bind "Alt Up" {{ MoveFocus "Up"; }}
        bind "Alt Down" {{ MoveFocus "Down"; }}
        bind "Alt 1" {{
            Run "zellij" "action" "override-layout" "{side_by_side}" "--retain-existing-terminal-panes" "--apply-only-to-active-tab" {{
                close_on_exit true
                name "NoMux Layout 2x1"
            }}
        }}
        bind "Alt 2" {{
            Run "zellij" "action" "override-layout" "{stacked}" "--retain-existing-terminal-panes" "--apply-only-to-active-tab" {{
                close_on_exit true
                name "NoMux Layout 1x2"
            }}
        }}
        bind "Alt 4" {{
            Run "zellij" "action" "override-layout" "{grid}" "--retain-existing-terminal-panes" "--apply-only-to-active-tab" {{
                close_on_exit true
                name "NoMux Layout 2x2"
            }}
        }}
        bind "F10" {{ Detach; }}
    }}
}}
"#
    )
}

fn zellij_mouse_value(mouse: MouseMode) -> &'static str {
    match mouse {
        MouseMode::Auto | MouseMode::Enabled => "true",
        MouseMode::Disabled => "false",
    }
}

fn quick_layout(template: &str) -> String {
    template.replace("__NOMUX_ACTION_BAR__", QUICK_ACTION_BAR)
}

fn kdl_string(path: &Path) -> String {
    path.display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}
