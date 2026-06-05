use crate::{
    commands::workspace::WorkspaceSummary, metadata::ReconciledState, shell::quote_command_arg,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionPickerTable {
    pub rows: Vec<SessionPickerRow>,
}

impl SessionPickerTable {
    pub fn from_summaries(summaries: Vec<WorkspaceSummary>) -> Self {
        Self::from_summaries_for_project(summaries, None)
    }

    pub fn from_summaries_for_project(
        summaries: Vec<WorkspaceSummary>,
        current_project_path: Option<&str>,
    ) -> Self {
        let mut rows: Vec<_> = summaries.into_iter().map(SessionPickerRow::from).collect();
        rows.sort_by(|left, right| {
            left.state
                .rank()
                .cmp(&right.state.rank())
                .then_with(|| {
                    project_match_rank(right, current_project_path)
                        .cmp(&project_match_rank(left, current_project_path))
                })
                .then_with(|| right.last_used.cmp(&left.last_used))
                .then_with(|| left.name.cmp(&right.name))
        });
        Self { rows }
    }

    pub fn footer(mode: SessionPickerFooterMode) -> SessionPickerFooter {
        match mode {
            SessionPickerFooterMode::Interactive => SessionPickerFooter {
                lines: vec![
                    "[Enter] Attach   [N] New   [K] Kill...   [D] Doctor   [F1/?] Help".to_string(),
                ],
            },
            SessionPickerFooterMode::Commands => SessionPickerFooter {
                lines: vec![
                    "New: nomux new [name]".to_string(),
                    "Help: nomux help".to_string(),
                    "Attach: nomux attach <name>".to_string(),
                ],
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionPickerFooter {
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionPickerFooterMode {
    Interactive,
    Commands,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LobbyChoice {
    Row(usize),
    New,
    Doctor,
    Help,
    Quit,
}

pub fn parse_lobby_choice(input: &str, row_count: usize) -> anyhow::Result<LobbyChoice> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        if row_count == 0 {
            anyhow::bail!("no sessions to choose");
        }
        return Ok(LobbyChoice::Row(0));
    }

    match trimmed.to_ascii_lowercase().as_str() {
        "n" => Ok(LobbyChoice::New),
        "d" => Ok(LobbyChoice::Doctor),
        "?" | "h" | "help" => Ok(LobbyChoice::Help),
        "q" | "quit" | "esc" => Ok(LobbyChoice::Quit),
        value => {
            let number: usize = value
                .parse()
                .map_err(|_| anyhow::anyhow!("unknown choice '{trimmed}'"))?;
            if number == 0 || number > row_count {
                anyhow::bail!("choose 1-{row_count}, Enter, n, d, ?, or q");
            }
            Ok(LobbyChoice::Row(number - 1))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionPickerRow {
    pub name: String,
    pub backend_session: String,
    pub project_path: Option<String>,
    pub layout: String,
    pub state: SessionPickerState,
    pub state_label: &'static str,
    pub panes: String,
    pub pane_summary: Option<String>,
    pub last_used: Option<String>,
    pub primary_action: SessionPickerAction,
}

impl From<WorkspaceSummary> for SessionPickerRow {
    fn from(summary: WorkspaceSummary) -> Self {
        let state = SessionPickerState::from(summary.state);
        let panes = summary
            .pane_count
            .map(known_pane_label)
            .unwrap_or_else(|| "unknown panes".to_string());
        let primary_action = match state {
            SessionPickerState::Running => SessionPickerAction::Attach {
                command: format!("nomux attach {}", quote_command_arg(&summary.display_name)),
            },
            SessionPickerState::Exited => SessionPickerAction::Resurrect {
                command: format!("nomux attach {}", quote_command_arg(&summary.display_name)),
            },
            SessionPickerState::Stale => SessionPickerAction::Cleanup {
                command: format!(
                    "nomux cleanup {} --yes",
                    quote_command_arg(&summary.display_name)
                ),
            },
            SessionPickerState::Unmanaged => SessionPickerAction::InspectBackend {
                command: format!(
                    "zellij attach {}",
                    quote_command_arg(&summary.backend_session)
                ),
            },
        };

        Self {
            name: summary.display_name,
            backend_session: summary.backend_session,
            project_path: summary.project_path,
            layout: summary.layout,
            state,
            state_label: state.label(),
            panes,
            pane_summary: summary.pane_summary,
            last_used: summary.last_used_at,
            primary_action,
        }
    }
}

impl SessionPickerRow {
    pub fn pane_detail_text(&self) -> Option<String> {
        match self.state {
            SessionPickerState::Running => self
                .pane_summary
                .as_ref()
                .map(|summary| format!("Panes: {summary}")),
            SessionPickerState::Exited | SessionPickerState::Stale => {
                let summary = self.pane_summary.as_deref().unwrap_or(self.panes.as_str());
                Some(format!("Last known panes: {summary}"))
            }
            SessionPickerState::Unmanaged => {
                Some("Native Zellij session without NoMux metadata.".to_string())
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionPickerState {
    Running,
    Exited,
    Stale,
    Unmanaged,
}

impl SessionPickerState {
    fn rank(self) -> u8 {
        match self {
            Self::Running => 0,
            Self::Exited => 1,
            Self::Stale => 2,
            Self::Unmanaged => 3,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Exited => "exited",
            Self::Stale => "stale metadata",
            Self::Unmanaged => "native backend",
        }
    }
}

impl From<ReconciledState> for SessionPickerState {
    fn from(state: ReconciledState) -> Self {
        match state {
            ReconciledState::Normal => Self::Running,
            ReconciledState::ExitedBackendSession => Self::Exited,
            ReconciledState::StaleMetadata => Self::Stale,
            ReconciledState::UnmanagedBackendSession => Self::Unmanaged,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionPickerAction {
    Attach { command: String },
    Resurrect { command: String },
    Cleanup { command: String },
    InspectBackend { command: String },
}

fn known_pane_label(count: usize) -> String {
    let noun = if count == 1 { "pane" } else { "panes" };
    format!("{count} known {noun}")
}

fn project_match_rank(row: &SessionPickerRow, current_project_path: Option<&str>) -> u8 {
    match (row.project_path.as_deref(), current_project_path) {
        (Some(project_path), Some(current)) if project_path == current => 1,
        _ => 0,
    }
}
