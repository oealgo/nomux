use crate::{
    backend::{
        zellij::{ZellijBackend, ZellijCapability},
        Backend, BackendSession,
    },
    config::{load_config_with_project, MouseMode},
    layouts::app_shell_plugin_path,
    metadata::read_metadata,
    paths::NomuxPaths,
};
use std::collections::HashSet;
use std::{env, fs, path::PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorReport {
    pub zellij: String,
    pub zellij_capabilities: Vec<String>,
    pub config: String,
    pub app_shell: String,
    pub mouse: String,
    pub metadata: String,
    pub terminal: String,
}

pub fn build_report() -> DoctorReport {
    let backend = ZellijBackend::new("zellij");
    let (zellij, zellij_capabilities) = match backend.version() {
        Ok(version) => {
            let parsed = crate::backend::zellij::parse_zellij_version(&version);
            (
                format!("found {version}"),
                zellij_capability_lines(Some(&version), parsed),
            )
        }
        Err(err) => (
            format!("not usable: {err}"),
            zellij_capability_lines(None, None),
        ),
    };

    let backend_sessions = backend.list_sessions().ok();
    let (config, app_shell, mouse, metadata) = match NomuxPaths::resolve() {
        Ok(paths) => (
            config_summary(&paths),
            app_shell_summary(&paths),
            mouse_summary(&paths),
            metadata_summary(&paths, backend_sessions.as_deref()),
        ),
        Err(err) => {
            let message = format!("path resolution failed: {err}");
            (message.clone(), message.clone(), message.clone(), message)
        }
    };

    DoctorReport {
        zellij,
        zellij_capabilities,
        config,
        app_shell,
        mouse,
        metadata,
        terminal: terminal_summary(),
    }
}

fn zellij_capability_lines(
    version: Option<&str>,
    parsed: Option<crate::backend::zellij::ZellijVersion>,
) -> Vec<String> {
    let mut lines = Vec::new();
    lines.push(format!(
        "Zellij version: {}",
        version.unwrap_or("unavailable")
    ));
    lines.push(format!(
        "native detach: {}",
        capability_label(parsed, ZellijCapability::ActionDetach)
    ));
    lines.push(format!(
        "native session manager: {}",
        capability_label(parsed, ZellijCapability::SessionManager)
    ));
    lines.push(format!(
        "native layout manager: {}",
        capability_label(parsed, ZellijCapability::LayoutManager)
    ));
    lines.push(format!(
        "native mouse resize: {}",
        capability_label(parsed, ZellijCapability::MouseResize)
    ));
    lines.push("NoMux does not silently install or replace Zellij.".to_string());
    if version.is_none() {
        lines.push(
            "Install or update Zellij from official docs: https://zellij.dev/documentation/installation.html"
                .to_string(),
        );
    }
    lines
}

fn capability_label(
    version: Option<crate::backend::zellij::ZellijVersion>,
    capability: ZellijCapability,
) -> &'static str {
    match version {
        Some(version) if version.supports(capability) => "available",
        Some(_) => "unavailable",
        None => "unknown",
    }
}

fn app_shell_summary(paths: &NomuxPaths) -> String {
    let plugin_path = app_shell_plugin_path(paths);
    match load_config_with_project(&paths.config_path, &project_config_path()) {
        Ok(config) => {
            let mode = format!("{:?}", config.ui.app_shell).to_ascii_lowercase();
            if plugin_path.exists() {
                format!(
                    "mode={mode}; plugin artifact found at {}; new sessions use clickable app shell",
                    plugin_path.display()
                )
            } else {
                format!(
                    "mode={mode}; plugin artifact missing at {}; new sessions use fallback strip",
                    plugin_path.display()
                )
            }
        }
        Err(err) => format!(
            "unknown; config invalid: {err:#}; expected plugin artifact path {}",
            plugin_path.display()
        ),
    }
}

fn config_summary(paths: &NomuxPaths) -> String {
    let project_config_path = project_config_path();
    if !paths.config_path.exists() && !project_config_path.exists() {
        return format!(
            "missing, using defaults at {} and {}",
            paths.config_path.display(),
            project_config_path.display()
        );
    }

    match load_config_with_project(&paths.config_path, &project_config_path) {
        Ok(config) => format!(
            "ok at {} and {} (saved_commands={} menu_entries={} saved_prompts={} pane_presets={})",
            paths.config_path.display(),
            project_config_path.display(),
            config.saved_commands.len(),
            config.menu_entries.len(),
            config.saved_prompts.len(),
            config.pane_presets.len()
        ),
        Err(err) => format!("invalid: {err:#}"),
    }
}

fn project_config_path() -> PathBuf {
    env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(".nomux")
        .join("config.toml")
}

fn mouse_summary(paths: &NomuxPaths) -> String {
    match load_config_with_project(&paths.config_path, &project_config_path()) {
        Ok(config) => format!(
            "configured mouse mode: {}; live capture: unknown; press F12 inside a NoMux session to toggle it for the current client; fallback: set mouse = \"disabled\" if selection/copy is more important than click/drag pane control",
            mouse_mode_label(&config.ui.mouse)
        ),
        Err(err) => format!("configured mouse mode: unknown; config invalid: {err:#}"),
    }
}

fn mouse_mode_label(mode: &MouseMode) -> &'static str {
    match mode {
        MouseMode::Auto => "auto",
        MouseMode::Enabled => "enabled",
        MouseMode::Disabled => "disabled",
    }
}

fn metadata_summary(paths: &NomuxPaths, backend_sessions: Option<&[BackendSession]>) -> String {
    if !paths.metadata_dir.exists() {
        return format!(
            "missing, will create on first managed session at {}",
            paths.metadata_dir.display()
        );
    }

    match fs::read_dir(&paths.metadata_dir) {
        Ok(entries) => {
            let metadata_entries: Vec<_> = entries
                .filter_map(Result::ok)
                .filter(|entry| {
                    entry.path().extension().and_then(|value| value.to_str()) == Some("json")
                })
                .filter_map(|entry| read_metadata(&entry.path()).ok())
                .collect();
            let count = metadata_entries.len();

            if let Some(backend_sessions) = backend_sessions {
                let backend_names: HashSet<_> = backend_sessions
                    .iter()
                    .map(|session| session.name.as_str())
                    .collect();
                let stale_count = metadata_entries
                    .iter()
                    .filter(|metadata| !backend_names.contains(metadata.backend_session.as_str()))
                    .count();
                if stale_count > 0 {
                    return format!(
                        "ok at {} ({count} session metadata files, stale={stale_count}; run `nomux cleanup <name> --yes`)",
                        paths.metadata_dir.display()
                    );
                }
            }

            format!(
                "ok at {} ({count} session metadata files)",
                paths.metadata_dir.display()
            )
        }
        Err(err) => format!("not readable at {}: {err}", paths.metadata_dir.display()),
    }
}

fn terminal_summary() -> String {
    let term = std::env::var("TERM").unwrap_or_else(|_| "unknown".to_string());
    let no_color = std::env::var_os("NO_COLOR").is_some();
    let inside_tmux = std::env::var("TMUX").is_ok();
    let inside_zellij = std::env::var("ZELLIJ").is_ok();
    let inside_ssh = std::env::var("SSH_CONNECTION").is_ok() || std::env::var("SSH_TTY").is_ok();
    let color = if no_color || term == "dumb" {
        "disabled"
    } else {
        "available"
    };
    let unicode = if term == "dumb" {
        "limited"
    } else {
        "available"
    };
    let mut warnings = Vec::new();

    if term == "dumb" {
        warnings.push("dumb-terminal");
    }
    if inside_tmux || inside_zellij {
        warnings.push("nested-mux");
    }
    if inside_ssh {
        warnings.push("ssh");
    }
    if no_color {
        warnings.push("no-color");
    }

    let warnings = if warnings.is_empty() {
        "none".to_string()
    } else {
        warnings.join(",")
    };

    format!(
        "TERM={term} color={color} unicode={unicode} ssh={inside_ssh} tmux={inside_tmux} zellij={inside_zellij} warnings={warnings}"
    )
}

pub fn print_report(report: &DoctorReport) {
    println!("Zellij: {}", report.zellij);
    for line in &report.zellij_capabilities {
        println!("{line}");
    }
    println!("Config: {}", report.config);
    println!("App Shell: {}", report.app_shell);
    println!("Mouse: {}", report.mouse);
    println!("Metadata: {}", report.metadata);
    println!("Terminal: {}", report.terminal);
}
