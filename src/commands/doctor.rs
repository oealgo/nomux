use crate::{backend::zellij::ZellijBackend, config::load_config, paths::NomuxPaths};
use std::fs;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorReport {
    pub zellij: String,
    pub config: String,
    pub metadata: String,
    pub terminal: String,
}

pub fn build_report() -> DoctorReport {
    let backend = ZellijBackend::new("zellij");
    let zellij = match backend.version() {
        Ok(version) => format!("found {version}"),
        Err(err) => format!("not usable: {err}"),
    };

    let (config, metadata) = match NomuxPaths::resolve() {
        Ok(paths) => (config_summary(&paths), metadata_summary(&paths)),
        Err(err) => {
            let message = format!("path resolution failed: {err}");
            (message.clone(), message)
        }
    };

    DoctorReport {
        zellij,
        config,
        metadata,
        terminal: terminal_summary(),
    }
}

fn config_summary(paths: &NomuxPaths) -> String {
    if !paths.config_path.exists() {
        return format!("missing, using defaults at {}", paths.config_path.display());
    }

    match load_config(&paths.config_path) {
        Ok(_) => format!("ok at {}", paths.config_path.display()),
        Err(err) => format!("invalid at {}: {err:#}", paths.config_path.display()),
    }
}

fn metadata_summary(paths: &NomuxPaths) -> String {
    if !paths.metadata_dir.exists() {
        return format!(
            "missing, will create on first workspace at {}",
            paths.metadata_dir.display()
        );
    }

    match fs::read_dir(&paths.metadata_dir) {
        Ok(entries) => {
            let count = entries
                .filter_map(Result::ok)
                .filter(|entry| {
                    entry.path().extension().and_then(|value| value.to_str()) == Some("json")
                })
                .count();
            format!(
                "ok at {} ({count} workspace files)",
                paths.metadata_dir.display()
            )
        }
        Err(err) => format!("not readable at {}: {err}", paths.metadata_dir.display()),
    }
}

fn terminal_summary() -> String {
    let term = std::env::var("TERM").unwrap_or_else(|_| "unknown".to_string());
    let inside_tmux = std::env::var("TMUX").is_ok();
    let inside_zellij = std::env::var("ZELLIJ").is_ok();
    format!("TERM={term} tmux={inside_tmux} zellij={inside_zellij}")
}

pub fn print_report(report: &DoctorReport) {
    println!("Zellij: {}", report.zellij);
    println!("Config: {}", report.config);
    println!("Metadata: {}", report.metadata);
    println!("Terminal: {}", report.terminal);
}
