use crate::{
    config::MouseMode,
    metadata::{PaneKind, PaneMetadata},
    paths::NomuxPaths,
    shell::quote_command_arg,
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

const QUICK_ACTION_BAR: &str = r#"if command -v nomux >/dev/null 2>&1; then nomux action bar --width 80; else printf '%s\n' 'NoMux: F2 New Pane | F3 Split Right | F4 Split Down | F7 Focus Next | F10 Leave' 'More: F6 Close Pane... | F8 Zoom | F12 Mouse' 'F1/F9 require nomux in PATH.'; fi; tail -f /dev/null"#;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltinLayoutContext {
    pub workspace_name: String,
    pub mouse: MouseMode,
}

pub fn materialize_builtin_layout(paths: &NomuxPaths, name: &str) -> anyhow::Result<PathBuf> {
    materialize_builtin_layout_with_context(paths, name, None, true)
}

pub fn materialize_builtin_layout_with_context(
    paths: &NomuxPaths,
    name: &str,
    context: Option<BuiltinLayoutContext>,
    show_action_bar: bool,
) -> anyhow::Result<PathBuf> {
    let layout = builtin_layout(name)?;

    let layout_dir = paths.home_dir.join("layouts");
    std::fs::create_dir_all(&layout_dir)?;
    let layout_path = layout_dir.join(format!("{name}.kdl"));
    std::fs::write(
        &layout_path,
        builtin_layout_contents(layout, context.as_ref(), show_action_bar),
    )?;
    Ok(layout_path)
}

pub fn materialize_quick_layouts(paths: &NomuxPaths) -> anyhow::Result<QuickLayoutPaths> {
    materialize_quick_layouts_with_action_bar(paths, true)
}

pub fn materialize_quick_layouts_with_action_bar(
    paths: &NomuxPaths,
    show_action_bar: bool,
) -> anyhow::Result<QuickLayoutPaths> {
    let layout_dir = paths.home_dir.join("layouts");
    std::fs::create_dir_all(&layout_dir)?;

    let side_by_side = layout_dir.join("quick-2x1.kdl");
    let stacked = layout_dir.join("quick-1x2.kdl");
    let grid = layout_dir.join("quick-2x2.kdl");

    std::fs::write(
        &side_by_side,
        quick_layout(QUICK_2X1_LAYOUT, show_action_bar),
    )?;
    std::fs::write(&stacked, quick_layout(QUICK_1X2_LAYOUT, show_action_bar))?;
    std::fs::write(&grid, quick_layout(QUICK_2X2_LAYOUT, show_action_bar))?;

    Ok(QuickLayoutPaths {
        side_by_side,
        stacked,
        grid,
    })
}

pub fn quick_layout_path(paths: &NomuxPaths, shape: &str) -> anyhow::Result<PathBuf> {
    quick_layout_path_with_action_bar(paths, shape, true)
}

pub fn quick_layout_path_with_action_bar(
    paths: &NomuxPaths,
    shape: &str,
    show_action_bar: bool,
) -> anyhow::Result<PathBuf> {
    let quick = materialize_quick_layouts_with_action_bar(paths, show_action_bar)?;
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
    resolve_layout_reference_with_context(paths, layout, None, true)
}

pub fn resolve_layout_reference_with_context(
    paths: &NomuxPaths,
    layout: &str,
    context: Option<BuiltinLayoutContext>,
    show_action_bar: bool,
) -> anyhow::Result<String> {
    if BUILTIN_LAYOUTS.iter().any(|builtin| builtin.name == layout) {
        Ok(
            materialize_builtin_layout_with_context(paths, layout, context, show_action_bar)?
                .display()
                .to_string(),
        )
    } else {
        Ok(layout.to_string())
    }
}

fn builtin_layout_contents(
    layout: &BuiltinLayout,
    context: Option<&BuiltinLayoutContext>,
    show_action_bar: bool,
) -> String {
    let contents = if show_action_bar {
        layout.contents.to_string()
    } else {
        strip_action_bar_pane(layout.contents)
    };
    let Some(context) = context else {
        return contents;
    };
    contents.replace(
        "nomux action bar --width 80",
        &kdl_string_escape(&format!(
            "nomux action bar --width 80 --workspace-name {} --pane-count {} --mouse {}",
            quote_command_arg(&context.workspace_name),
            layout.panes.len(),
            mouse_context(context.mouse.clone())
        )),
    )
}

pub fn materialize_zellij_config(
    paths: &NomuxPaths,
    mouse: MouseMode,
    show_action_bar: bool,
) -> anyhow::Result<PathBuf> {
    let quick = materialize_quick_layouts_with_action_bar(paths, show_action_bar)?;
    let config_dir = paths.home_dir.join("zellij");
    std::fs::create_dir_all(&config_dir)?;
    let config_path = config_dir.join("config.kdl");
    std::fs::write(&config_path, zellij_config(&quick, mouse))?;
    Ok(config_path)
}

fn zellij_config(_quick: &QuickLayoutPaths, mouse: MouseMode) -> String {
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
            Run "sh" "-lc" "nomux action --workspace \"$ZELLIJ_SESSION_NAME\" layout 2x1" {{
                name "NoMux Layout 2x1"
            }}
        }}
        bind "Alt 2" {{
            Run "sh" "-lc" "nomux action --workspace \"$ZELLIJ_SESSION_NAME\" layout 1x2" {{
                name "NoMux Layout 1x2"
            }}
        }}
        bind "Alt 4" {{
            Run "sh" "-lc" "nomux action --workspace \"$ZELLIJ_SESSION_NAME\" layout 2x2" {{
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

fn quick_layout(template: &str, show_action_bar: bool) -> String {
    let contents = if show_action_bar {
        template.to_string()
    } else {
        strip_action_bar_pane(template)
    };
    contents.replace("__NOMUX_ACTION_BAR__", QUICK_ACTION_BAR)
}

fn strip_action_bar_pane(contents: &str) -> String {
    let mut output = Vec::new();
    let mut skipping = false;
    let mut brace_depth = 0usize;

    for line in contents.lines() {
        if !skipping && line.contains("pane size=8 borderless=true command=\"sh\"") {
            skipping = true;
            brace_depth = line
                .matches('{')
                .count()
                .saturating_sub(line.matches('}').count());
            if brace_depth == 0 {
                skipping = false;
            }
            continue;
        }

        if skipping {
            brace_depth += line.matches('{').count();
            brace_depth = brace_depth.saturating_sub(line.matches('}').count());
            if brace_depth == 0 {
                skipping = false;
            }
            continue;
        }

        output.push(line);
    }

    format!("{}\n", output.join("\n"))
}

fn mouse_context(mouse: MouseMode) -> &'static str {
    match mouse {
        MouseMode::Auto | MouseMode::Enabled => "on",
        MouseMode::Disabled => "off",
    }
}

fn kdl_string_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}
