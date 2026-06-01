use crate::backend::zellij::ZellijBackend;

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

    DoctorReport {
        zellij,
        config: "config parser covered by Phase 0C.1 tests".to_string(),
        metadata: "metadata directory check is part of Phase 1 MVP".to_string(),
        terminal: terminal_summary(),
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
