use crate::{
    metadata::{PaneKind, PaneMetadata},
    paths::NomuxPaths,
};
use std::path::PathBuf;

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

pub fn materialize_builtin_layout(paths: &NomuxPaths, name: &str) -> anyhow::Result<PathBuf> {
    let layout = builtin_layout(name)?;

    let layout_dir = paths.home_dir.join("layouts");
    std::fs::create_dir_all(&layout_dir)?;
    let layout_path = layout_dir.join(format!("{name}.kdl"));
    std::fs::write(&layout_path, layout.contents)?;
    Ok(layout_path)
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

pub fn materialize_zellij_config(paths: &NomuxPaths) -> anyhow::Result<PathBuf> {
    let config_dir = paths.home_dir.join("zellij");
    std::fs::create_dir_all(&config_dir)?;
    let config_path = config_dir.join("config.kdl");
    std::fs::write(&config_path, NOMUX_ZELLIJ_CONFIG)?;
    Ok(config_path)
}
