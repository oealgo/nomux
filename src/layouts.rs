use crate::paths::NomuxPaths;
use std::path::PathBuf;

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
    let contents = match name {
        "simple" => include_str!("../layouts/simple.kdl"),
        "default" => include_str!("../layouts/default.kdl"),
        "dev" => include_str!("../layouts/dev.kdl"),
        "monitor" => include_str!("../layouts/monitor.kdl"),
        "grid" => include_str!("../layouts/grid.kdl"),
        other => anyhow::bail!("unknown built-in layout '{other}'"),
    };

    let layout_dir = paths.home_dir.join("layouts");
    std::fs::create_dir_all(&layout_dir)?;
    let layout_path = layout_dir.join(format!("{name}.kdl"));
    std::fs::write(&layout_path, contents)?;
    Ok(layout_path)
}

pub fn resolve_layout_reference(paths: &NomuxPaths, layout: &str) -> anyhow::Result<String> {
    match layout {
        "simple" | "default" | "dev" | "monitor" | "grid" => {
            Ok(materialize_builtin_layout(paths, layout)?
                .display()
                .to_string())
        }
        other => Ok(other.to_string()),
    }
}

pub fn materialize_zellij_config(paths: &NomuxPaths) -> anyhow::Result<PathBuf> {
    let config_dir = paths.home_dir.join("zellij");
    std::fs::create_dir_all(&config_dir)?;
    let config_path = config_dir.join("config.kdl");
    std::fs::write(&config_path, NOMUX_ZELLIJ_CONFIG)?;
    Ok(config_path)
}
