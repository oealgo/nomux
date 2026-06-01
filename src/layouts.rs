use crate::paths::NomuxPaths;
use std::path::PathBuf;

pub fn materialize_builtin_layout(paths: &NomuxPaths, name: &str) -> anyhow::Result<PathBuf> {
    let contents = match name {
        "simple" => include_str!("../layouts/simple.kdl"),
        "monitor" => include_str!("../layouts/monitor.kdl"),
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
        "simple" | "monitor" => Ok(materialize_builtin_layout(paths, layout)?
            .display()
            .to_string()),
        other => Ok(other.to_string()),
    }
}
