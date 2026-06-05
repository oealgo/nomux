use crate::{
    config::{AppShellMode, MouseMode},
    metadata::{PaneKind, PaneMetadata},
    paths::NomuxPaths,
    shell::quote_command_arg,
};
use directories::ProjectDirs;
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
        name: "demo",
        description: "guided demo workspace",
        contents: include_str!("../layouts/demo.kdl"),
        panes: &[
            BuiltinPane {
                id: "pane-shell",
                label: "shell",
                kind: PaneKind::Shell,
                command: None,
            },
            BuiltinPane {
                id: "pane-demo-notes",
                label: "demo notes",
                kind: PaneKind::Command,
                command: Some("NoMux demo notes"),
            },
            BuiltinPane {
                id: "pane-sample-log",
                label: "sample log",
                kind: PaneKind::Command,
                command: Some("sample demo log"),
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

const QUICK_ACTION_BAR: &str = r#"if command -v nomux >/dev/null 2>&1; then nomux action bar --watch; else printf '%s\n' 'NoMux  Session | Pane | Tabs | Layout | Commands | Help' '[F10] Leave  [F1] Help  [F2] New  [F3] Split>  [F4] Splitv  nomux = switch workspace'; tail -f /dev/null; fi"#;

const QUICK_2X1_LAYOUT: &str = r#"layout {
    pane size=1 borderless=true {
        plugin location="zellij:tab-bar"
    }
    pane split_direction="vertical" {
        pane name="left"
        pane name="right"
    }
    pane size=2 borderless=true command="sh" {
        args "-lc" "__NOMUX_ACTION_BAR__"
    }
    pane size=1 borderless=true {
        plugin location="zellij:status-bar"
    }
}
"#;

const QUICK_1X2_LAYOUT: &str = r#"layout {
    pane size=1 borderless=true {
        plugin location="zellij:tab-bar"
    }
    pane split_direction="horizontal" {
        pane name="top"
        pane name="bottom"
    }
    pane size=2 borderless=true command="sh" {
        args "-lc" "__NOMUX_ACTION_BAR__"
    }
    pane size=1 borderless=true {
        plugin location="zellij:status-bar"
    }
}
"#;

const QUICK_2X2_LAYOUT: &str = r#"layout {
    pane size=1 borderless=true {
        plugin location="zellij:tab-bar"
    }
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
    pane size=2 borderless=true command="sh" {
        args "-lc" "__NOMUX_ACTION_BAR__"
    }
    pane size=1 borderless=true {
        plugin location="zellij:status-bar"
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionSurface {
    Disabled,
    Fallback,
    Plugin { wasm_path: PathBuf },
}

impl ActionSurface {
    pub fn from_mode(
        paths: &NomuxPaths,
        show_action_bar: bool,
        mode: AppShellMode,
    ) -> anyhow::Result<Self> {
        if !show_action_bar {
            return Ok(Self::Disabled);
        }

        let wasm_path = app_shell_plugin_path(paths);
        match mode {
            AppShellMode::Auto if wasm_path.exists() => {
                seed_app_shell_plugin_permissions(&wasm_path);
                Ok(Self::Plugin { wasm_path })
            }
            AppShellMode::Auto | AppShellMode::Fallback => Ok(Self::Fallback),
            AppShellMode::Plugin => {
                if wasm_path.exists() {
                    seed_app_shell_plugin_permissions(&wasm_path);
                    Ok(Self::Plugin { wasm_path })
                } else {
                    anyhow::bail!(
                        "NoMux app-shell plugin is not installed at {}; build it and copy nomux_app_shell.wasm there, or set ui.app_shell = \"fallback\"",
                        wasm_path.display()
                    )
                }
            }
        }
    }
}

pub fn app_shell_plugin_path(paths: &NomuxPaths) -> PathBuf {
    paths.home_dir.join("plugins").join("nomux_app_shell.wasm")
}

fn seed_app_shell_plugin_permissions(wasm_path: &Path) {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return;
    };
    if !wasm_path.starts_with(&home) {
        return;
    }
    let Some(project_dirs) = ProjectDirs::from("org", "Zellij Contributors", "Zellij") else {
        return;
    };
    let cache_path = project_dirs.cache_dir().join("permissions.kdl");
    let _ = append_app_shell_permission_cache(&cache_path, wasm_path);
}

pub fn append_app_shell_permission_cache(
    cache_path: &PathBuf,
    wasm_path: &Path,
) -> anyhow::Result<()> {
    let plugin_key = wasm_path.display().to_string();
    let cache = std::fs::read_to_string(cache_path).unwrap_or_default();
    if cache_contains_app_shell_permissions(&cache, &plugin_key) {
        return Ok(());
    }

    if let Some(parent) = cache_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut updated = cache;
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&app_shell_permission_cache_entry(&plugin_key));
    std::fs::write(cache_path, updated)?;
    Ok(())
}

fn cache_contains_app_shell_permissions(cache: &str, plugin_key: &str) -> bool {
    let key = kdl_node_name_escape(plugin_key);
    let mut remaining = cache;
    while let Some(index) = remaining.find(&key) {
        let node = &remaining[index..];
        let node = node.split_once("\n}").map(|(node, _)| node).unwrap_or(node);
        if [
            "ReadApplicationState",
            "ChangeApplicationState",
            "RunCommands",
            "OpenTerminalsOrPlugins",
            "WriteToStdin",
        ]
        .iter()
        .all(|permission| node.contains(permission))
        {
            return true;
        }
        remaining = &remaining[index + key.len()..];
    }
    false
}

fn app_shell_permission_cache_entry(plugin_key: &str) -> String {
    format!(
        r#"{key} {{
    ReadApplicationState
    ChangeApplicationState
    RunCommands
    OpenTerminalsOrPlugins
    WriteToStdin
}}
"#,
        key = kdl_node_name_escape(plugin_key)
    )
}

fn kdl_node_name_escape(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn materialize_builtin_layout(paths: &NomuxPaths, name: &str) -> anyhow::Result<PathBuf> {
    materialize_builtin_layout_with_context(paths, name, None, ActionSurface::Fallback)
}

pub fn materialize_builtin_layout_with_context(
    paths: &NomuxPaths,
    name: &str,
    context: Option<BuiltinLayoutContext>,
    surface: ActionSurface,
) -> anyhow::Result<PathBuf> {
    let layout = builtin_layout(name)?;

    let layout_dir = paths.home_dir.join("layouts");
    std::fs::create_dir_all(&layout_dir)?;
    let layout_path = layout_dir.join(format!("{name}.kdl"));
    std::fs::write(
        &layout_path,
        builtin_layout_contents(layout, context.as_ref(), &surface),
    )?;
    Ok(layout_path)
}

pub fn materialize_quick_layouts(paths: &NomuxPaths) -> anyhow::Result<QuickLayoutPaths> {
    materialize_quick_layouts_with_surface(paths, ActionSurface::Fallback)
}

pub fn materialize_quick_layouts_with_action_bar(
    paths: &NomuxPaths,
    show_action_bar: bool,
) -> anyhow::Result<QuickLayoutPaths> {
    let surface = if show_action_bar {
        ActionSurface::Fallback
    } else {
        ActionSurface::Disabled
    };
    materialize_quick_layouts_with_surface(paths, surface)
}

pub fn materialize_quick_layouts_with_surface(
    paths: &NomuxPaths,
    surface: ActionSurface,
) -> anyhow::Result<QuickLayoutPaths> {
    materialize_quick_layouts_with_surface_and_context(paths, surface, None)
}

pub fn materialize_quick_layouts_with_surface_and_context(
    paths: &NomuxPaths,
    surface: ActionSurface,
    context: Option<&BuiltinLayoutContext>,
) -> anyhow::Result<QuickLayoutPaths> {
    let layout_dir = paths.home_dir.join("layouts");
    std::fs::create_dir_all(&layout_dir)?;

    let side_by_side = layout_dir.join("quick-2x1.kdl");
    let stacked = layout_dir.join("quick-1x2.kdl");
    let grid = layout_dir.join("quick-2x2.kdl");

    std::fs::write(
        &side_by_side,
        quick_layout(QUICK_2X1_LAYOUT, &surface, context),
    )?;
    std::fs::write(&stacked, quick_layout(QUICK_1X2_LAYOUT, &surface, context))?;
    std::fs::write(&grid, quick_layout(QUICK_2X2_LAYOUT, &surface, context))?;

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
    resolve_layout_reference_with_context(paths, layout, None, ActionSurface::Fallback)
}

pub fn resolve_layout_reference_with_context(
    paths: &NomuxPaths,
    layout: &str,
    context: Option<BuiltinLayoutContext>,
    surface: ActionSurface,
) -> anyhow::Result<String> {
    if BUILTIN_LAYOUTS.iter().any(|builtin| builtin.name == layout) {
        Ok(
            materialize_builtin_layout_with_context(paths, layout, context, surface)?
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
    surface: &ActionSurface,
) -> String {
    let contents = match surface {
        ActionSurface::Disabled => strip_action_bar_pane(layout.contents),
        ActionSurface::Fallback => layout.contents.to_string(),
        ActionSurface::Plugin { wasm_path } => {
            replace_action_bar_pane_with_top_plugin(layout.contents, wasm_path, 2, context)
        }
    };
    let Some(context) = context else {
        return contents;
    };
    contents.replace(
        "nomux action bar --watch",
        &kdl_string_escape(&format!(
            "nomux action bar --watch --workspace-name {} --pane-count {} --mouse {}",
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
    materialize_zellij_config_with_surface(paths, mouse, quick)
}

pub fn materialize_zellij_config_with_surface(
    paths: &NomuxPaths,
    mouse: MouseMode,
    quick: QuickLayoutPaths,
) -> anyhow::Result<PathBuf> {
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
show_startup_tips false
show_release_notes false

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
        bind "Alt m" {{
            MoveFocus "Up";
            MessagePlugin {{
                name "nomux-open-menu"
                payload "open"
            }}
        }}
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

fn quick_layout(
    template: &str,
    surface: &ActionSurface,
    context: Option<&BuiltinLayoutContext>,
) -> String {
    let contents = match surface {
        ActionSurface::Disabled => strip_action_bar_pane(template),
        ActionSurface::Fallback => template.to_string(),
        ActionSurface::Plugin { wasm_path } => {
            replace_action_bar_pane_with_top_plugin(template, wasm_path, 2, context)
        }
    };
    contents.replace("__NOMUX_ACTION_BAR__", QUICK_ACTION_BAR)
}

fn strip_action_bar_pane(contents: &str) -> String {
    replace_action_bar_pane(contents, "")
}

fn replace_action_bar_pane_with_top_plugin(
    contents: &str,
    wasm_path: &Path,
    size: u16,
    context: Option<&BuiltinLayoutContext>,
) -> String {
    let stripped = strip_action_bar_pane(contents);
    let plugin = plugin_app_shell_pane(wasm_path, size, context);
    insert_after_native_tab_bar(&stripped, &plugin)
}

fn insert_after_native_tab_bar(contents: &str, insertion: &str) -> String {
    let mut output = Vec::new();
    let mut inserted = false;
    let mut tab_bar_depth: Option<usize> = None;

    for line in contents.lines() {
        output.push(line);
        if inserted {
            continue;
        }

        if let Some(depth) = tab_bar_depth.as_mut() {
            *depth += line.matches('{').count();
            *depth = depth.saturating_sub(line.matches('}').count());
            if *depth == 0 {
                output.extend(insertion.lines());
                inserted = true;
            }
            continue;
        }

        if line.contains("plugin location=\"zellij:tab-bar\"") {
            output.extend(insertion.lines());
            inserted = true;
            continue;
        }

        if line.trim().starts_with("pane")
            && line.contains("borderless=true")
            && !line.contains("command=")
        {
            tab_bar_depth = Some(
                line.matches('{')
                    .count()
                    .saturating_sub(line.matches('}').count()),
            );
        }
    }
    if !inserted {
        let mut fallback = Vec::new();
        let mut fallback_inserted = false;
        for line in contents.lines() {
            fallback.push(line);
            if !fallback_inserted && line.trim() == "layout {" {
                fallback.extend(insertion.lines());
                fallback_inserted = true;
            }
        }
        if !fallback_inserted {
            fallback.extend(insertion.lines());
        }
        return format!("{}\n", fallback.join("\n"));
    }
    format!("{}\n", output.join("\n"))
}

fn replace_action_bar_pane(contents: &str, replacement: &str) -> String {
    let mut output = Vec::new();
    let mut skipping = false;
    let mut brace_depth = 0usize;

    for line in contents.lines() {
        if !skipping && line.contains("pane size=2 borderless=true command=\"sh\"") {
            if !replacement.is_empty() {
                output.extend(replacement.lines());
            }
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

fn plugin_app_shell_pane(
    wasm_path: &Path,
    size: u16,
    context: Option<&BuiltinLayoutContext>,
) -> String {
    let location = format!("file:{}", wasm_path.display());
    let location = kdl_string_escape(&location);
    let menu_command = kdl_string_escape("nomux action menu --json --plugin-release");
    let workspace_line = context
        .map(|context| {
            format!(
                "            workspace_name \"{}\"\n",
                kdl_string_escape(&context.workspace_name)
            )
        })
        .unwrap_or_default();

    format!(
        r#"    pane name="nomux-app-shell" size={size} borderless=true {{
        plugin location="{location}" {{
            menu_command "{menu_command}"
{workspace_line}        }}
    }}"#
    )
}
