use crate::paths::NomuxPaths;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltinLayout {
    pub name: &'static str,
    pub description: &'static str,
    pub contents: &'static str,
}

pub const BUILTIN_LAYOUTS: &[BuiltinLayout] = &[
    BuiltinLayout {
        name: "simple",
        description: "shell plus NoMux action help",
        contents: include_str!("../layouts/simple.kdl"),
    },
    BuiltinLayout {
        name: "default",
        description: "shell with server and tests panes",
        contents: include_str!("../layouts/default.kdl"),
    },
    BuiltinLayout {
        name: "dev",
        description: "editor/shell with server and tests panes",
        contents: include_str!("../layouts/dev.kdl"),
    },
    BuiltinLayout {
        name: "monitor",
        description: "detached monitor workspace",
        contents: include_str!("../layouts/monitor.kdl"),
    },
    BuiltinLayout {
        name: "grid",
        description: "four shell panes",
        contents: include_str!("../layouts/grid.kdl"),
    },
];

pub const NOMUX_ZELLIJ_CONFIG: &str = r#"keybinds {
    shared_except "locked" {
        bind "F2" { NewPane; }
        bind "F3" { NewPane "Right"; }
        bind "F4" { NewPane "Down"; }
        bind "F5" { SwitchToMode "RenamePane"; PaneNameInput 0; }
        bind "F6" { CloseFocus; }
        bind "F7" { FocusNextPane; }
        bind "F8" { ToggleFocusFullscreen; }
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
