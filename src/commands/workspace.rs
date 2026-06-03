use crate::{
    backend::{Backend, BackendSession},
    layouts::builtin_layout_panes,
    metadata::{
        read_metadata, reconcile, write_metadata, PaneMetadata, ReconciledState, WorkspaceMetadata,
    },
    shell::quote_command_arg,
};
use anyhow::{bail, Context};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceSummary {
    pub display_name: String,
    pub backend_session: String,
    pub project_path: Option<String>,
    pub layout: String,
    pub state: ReconciledState,
    pub pane_count: Option<usize>,
    pub pane_summary: Option<String>,
    pub last_used_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionReport {
    pub sessions: Vec<WorkspaceSummary>,
    pub backend_warning: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefaultAction {
    StartNew,
    Attach(String),
    Lobby(Vec<WorkspaceSummary>),
}

pub struct WorkspaceManager<B> {
    backend: B,
    metadata_dir: PathBuf,
}

impl<B: Backend> WorkspaceManager<B> {
    pub fn new(backend: B, metadata_dir: impl Into<PathBuf>) -> Self {
        Self {
            backend,
            metadata_dir: metadata_dir.into(),
        }
    }

    pub fn default_action(&self) -> anyhow::Result<DefaultAction> {
        let report = self.session_report()?;
        Ok(default_action_for(report.sessions))
    }

    pub fn session_report(&self) -> anyhow::Result<SessionReport> {
        let metadata_entries = self.metadata_entries()?;
        match self.backend.list_sessions() {
            Ok(backend_sessions) => Ok(SessionReport {
                sessions: self.summarize_sessions(&metadata_entries, &backend_sessions),
                backend_warning: None,
            }),
            Err(err) => Ok(SessionReport {
                sessions: self.summarize_sessions(&metadata_entries, &[]),
                backend_warning: Some(format!("backend unavailable: {err}")),
            }),
        }
    }

    pub fn sessions(&self) -> anyhow::Result<Vec<WorkspaceSummary>> {
        Ok(self.session_report()?.sessions)
    }

    pub fn metadata_backend_sessions(&self) -> anyhow::Result<HashSet<String>> {
        Ok(self
            .metadata_entries()?
            .into_iter()
            .map(|entry| entry.metadata.backend_session)
            .collect())
    }

    pub fn create_workspace(
        &self,
        name: String,
        layout: String,
        detached: bool,
    ) -> anyhow::Result<WorkspaceMetadata> {
        self.create_workspace_with_action_bar(name, layout, detached, true)
    }

    pub fn create_workspace_with_action_bar(
        &self,
        name: String,
        layout: String,
        detached: bool,
        show_action_bar: bool,
    ) -> anyhow::Result<WorkspaceMetadata> {
        self.ensure_unique_name(&name)?;

        let mut metadata = WorkspaceMetadata::new(name, current_project_path(), layout);
        metadata.panes = panes_for_layout(&metadata.layout, show_action_bar);
        let path = self.metadata_path(&metadata);
        write_metadata(&path, &metadata)
            .with_context(|| format!("failed to write metadata at {}", path.display()))?;

        if let Err(err) =
            self.backend
                .create_session(&metadata.backend_session, &metadata.layout, detached)
        {
            let _ = fs::remove_file(&path);
            return Err(err).with_context(|| {
                format!(
                    "failed to create backend session {}",
                    metadata.backend_session
                )
            });
        }

        Ok(metadata)
    }

    pub fn available_workspace_name(&self, base: &str) -> anyhow::Result<String> {
        let used: HashSet<_> = self
            .metadata_entries()?
            .into_iter()
            .map(|entry| entry.metadata.display_name)
            .collect();
        if !used.contains(base) {
            return Ok(base.to_string());
        }
        for suffix in 2.. {
            let candidate = format!("{base}-{suffix}");
            if !used.contains(&candidate) {
                return Ok(candidate);
            }
        }
        unreachable!("unbounded suffix search must return a candidate")
    }

    pub fn attach_workspace(&self, selector: Option<&str>) -> anyhow::Result<WorkspaceMetadata> {
        let mut metadata = self.select_attachable_workspace(selector)?;
        self.backend
            .attach_session(&metadata.backend_session)
            .with_context(|| format!("failed to attach workspace {}", metadata.display_name))?;
        let path = self.metadata_path(&metadata);
        if !path.exists() {
            return Ok(metadata);
        }
        metadata.mark_used_now();
        write_metadata(&path, &metadata)
            .with_context(|| format!("failed to update metadata at {}", path.display()))?;
        Ok(metadata)
    }

    pub fn running_workspace(&self, selector: Option<&str>) -> anyhow::Result<WorkspaceMetadata> {
        self.select_running_workspace(selector)
    }

    pub fn attachable_workspace(
        &self,
        selector: Option<&str>,
    ) -> anyhow::Result<WorkspaceMetadata> {
        self.select_attachable_workspace(selector)
    }

    pub fn kill_workspace(
        &self,
        selector: &str,
        confirmed: bool,
    ) -> anyhow::Result<WorkspaceMetadata> {
        let metadata = self.select_workspace(Some(selector))?;
        if !confirmed {
            let project = metadata.project_path.as_deref().unwrap_or("unknown");
            bail!(
                "refusing to kill workspace {}\nProject: {}\nThis will terminate running commands in the workspace.\nConfirm with: nomux kill {} --yes",
                metadata.display_name,
                project,
                quote_command_arg(&metadata.display_name)
            );
        }

        let path = self.metadata_path(&metadata);
        remove_metadata_file(&path)?;
        if let Err(err) = self.backend.kill_session(&metadata.backend_session) {
            let _ = write_metadata(&path, &metadata);
            return Err(err)
                .with_context(|| format!("failed to kill workspace {}", metadata.display_name));
        }

        Ok(metadata)
    }

    pub fn cleanup_stale_workspace(
        &self,
        selector: &str,
        confirmed: bool,
    ) -> anyhow::Result<WorkspaceMetadata> {
        let metadata = self.select_workspace(Some(selector))?;
        if !confirmed {
            let project = metadata.project_path.as_deref().unwrap_or("unknown");
            bail!(
                "refusing to clean up workspace {}\nProject: {}\nThis only removes stale NoMux metadata; it does not kill running commands.\nConfirm with: nomux cleanup {} --yes",
                metadata.display_name,
                project,
                quote_command_arg(&metadata.display_name)
            );
        }

        let backend_sessions = self.backend.list_sessions()?;
        if backend_sessions
            .iter()
            .any(|session| session.name == metadata.backend_session)
        {
            bail!(
                "workspace {} is still running; use `nomux kill {} --yes` to stop it",
                metadata.display_name,
                quote_command_arg(&metadata.display_name)
            );
        }

        let path = self.metadata_path(&metadata);
        if path.exists() {
            fs::remove_file(&path)
                .with_context(|| format!("failed to remove metadata at {}", path.display()))?;
        }

        Ok(metadata)
    }

    fn summarize_sessions(
        &self,
        metadata_entries: &[MetadataEntry],
        backend_sessions: &[BackendSession],
    ) -> Vec<WorkspaceSummary> {
        let backend_sessions_by_name: std::collections::HashMap<_, _> = backend_sessions
            .iter()
            .map(|session| (session.name.as_str(), session))
            .collect();

        let mut summaries = Vec::new();
        let mut metadata_backend_sessions = HashSet::new();
        for item in metadata_entries {
            metadata_backend_sessions.insert(item.metadata.backend_session.as_str());
            let backend_session =
                backend_sessions_by_name.get(item.metadata.backend_session.as_str());
            let backend_exists = backend_session.is_some();
            summaries.push(WorkspaceSummary {
                display_name: item.metadata.display_name.clone(),
                backend_session: item.metadata.backend_session.clone(),
                project_path: item.metadata.project_path.clone(),
                layout: item.metadata.layout.clone(),
                state: if backend_session.is_some_and(|session| session.exited) {
                    ReconciledState::ExitedBackendSession
                } else {
                    reconcile(true, backend_exists)
                },
                pane_count: Some(item.metadata.panes.len()),
                pane_summary: pane_summary(&item.metadata.panes),
                last_used_at: last_used_at(&item.metadata),
            });
        }

        for session in backend_sessions {
            if session.name.starts_with("nomux-")
                && !metadata_backend_sessions.contains(session.name.as_str())
            {
                summaries.push(WorkspaceSummary {
                    display_name: session.name.clone(),
                    backend_session: session.name.clone(),
                    project_path: None,
                    layout: "unknown".to_string(),
                    state: if session.exited {
                        ReconciledState::ExitedBackendSession
                    } else {
                        ReconciledState::UnmanagedBackendSession
                    },
                    pane_count: None,
                    pane_summary: None,
                    last_used_at: None,
                });
            }
        }

        summaries.sort_by(|left, right| left.display_name.cmp(&right.display_name));
        summaries
    }

    fn ensure_unique_name(&self, name: &str) -> anyhow::Result<()> {
        if self
            .metadata_entries()?
            .iter()
            .any(|entry| entry.metadata.display_name == name)
        {
            bail!("workspace {name} already exists");
        }
        Ok(())
    }

    fn select_workspace(&self, selector: Option<&str>) -> anyhow::Result<WorkspaceMetadata> {
        let entries = self.metadata_entries()?;
        match selector {
            Some(selector) => entries
                .into_iter()
                .find(|entry| {
                    entry.metadata.display_name == selector
                        || entry.metadata.backend_session == selector
                        || entry.metadata.id.to_string() == selector
                })
                .map(|entry| entry.metadata)
                .ok_or_else(|| anyhow::anyhow!("workspace {selector} not found")),
            None => {
                if entries.len() == 1 {
                    Ok(entries.into_iter().next().expect("length checked").metadata)
                } else if entries.is_empty() {
                    bail!("no workspaces found; run nomux new <name>");
                } else {
                    bail!("multiple workspaces found; pass a workspace name");
                }
            }
        }
    }

    fn select_running_workspace(
        &self,
        selector: Option<&str>,
    ) -> anyhow::Result<WorkspaceMetadata> {
        let metadata = self.select_workspace(selector)?;
        let sessions = self.sessions()?;
        let summary = sessions
            .iter()
            .find(|summary| summary.backend_session == metadata.backend_session)
            .ok_or_else(|| anyhow::anyhow!("workspace {} is not running", metadata.display_name))?;

        if summary.state != ReconciledState::Normal {
            bail!(
                "workspace {} is {}; run `nomux sessions` and clean up stale metadata",
                metadata.display_name,
                state_label(&summary.state)
            );
        }

        Ok(metadata)
    }

    fn select_attachable_workspace(
        &self,
        selector: Option<&str>,
    ) -> anyhow::Result<WorkspaceMetadata> {
        match selector {
            Some(_) => {
                let metadata = self.select_workspace(selector)?;
                let sessions = self.sessions()?;
                let summary = sessions
                    .iter()
                    .find(|summary| summary.backend_session == metadata.backend_session)
                    .ok_or_else(|| {
                        anyhow::anyhow!("workspace {} is not running", metadata.display_name)
                    })?;

                if !matches!(
                    summary.state,
                    ReconciledState::Normal | ReconciledState::ExitedBackendSession
                ) {
                    bail!(
                        "workspace {} is {}; run `nomux sessions` and clean up stale metadata",
                        metadata.display_name,
                        state_label(&summary.state)
                    );
                }

                Ok(metadata)
            }
            None => {
                let metadata_entries = self.metadata_entries()?;
                let metadata_backend_names: HashSet<_> = metadata_entries
                    .iter()
                    .map(|entry| entry.metadata.backend_session.as_str())
                    .collect();
                let summaries: Vec<_> = self
                    .sessions()?
                    .into_iter()
                    .filter(|summary| {
                        metadata_backend_names.contains(summary.backend_session.as_str())
                            && matches!(
                                summary.state,
                                ReconciledState::Normal | ReconciledState::ExitedBackendSession
                            )
                    })
                    .collect();

                match summaries.as_slice() {
                    [summary] => metadata_entries
                        .into_iter()
                        .find(|entry| entry.metadata.backend_session == summary.backend_session)
                        .map(|entry| entry.metadata)
                        .ok_or_else(|| {
                            anyhow::anyhow!("workspace {} not found", summary.display_name)
                        }),
                    [] if metadata_entries.is_empty() => {
                        bail!("no workspaces found; run nomux new <name>")
                    }
                    [] => bail!("no attachable workspaces found; run `nomux sessions`"),
                    _ => bail!("multiple workspaces found; pass a workspace name"),
                }
            }
        }
    }

    fn metadata_entries(&self) -> anyhow::Result<Vec<MetadataEntry>> {
        if !self.metadata_dir.exists() {
            return Ok(Vec::new());
        }

        let mut entries = Vec::new();
        for entry in fs::read_dir(&self.metadata_dir)
            .with_context(|| format!("failed to read {}", self.metadata_dir.display()))?
        {
            let path = entry?.path();
            if path.extension().and_then(|value| value.to_str()) != Some("json") {
                continue;
            }
            let metadata = read_metadata(&path)
                .with_context(|| format!("failed to read metadata at {}", path.display()))?;
            entries.push(MetadataEntry { path, metadata });
        }
        entries.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(entries)
    }

    fn metadata_path(&self, metadata: &WorkspaceMetadata) -> PathBuf {
        self.metadata_dir.join(format!("{}.json", metadata.id))
    }
}

fn remove_metadata_file(path: &Path) -> anyhow::Result<()> {
    if path.exists() {
        fs::remove_file(path)
            .with_context(|| format!("failed to remove metadata at {}", path.display()))?;
    }
    Ok(())
}

fn last_used_at(metadata: &WorkspaceMetadata) -> Option<String> {
    match metadata.updated_at.as_str() {
        "" | "1970-01-01T00:00:00Z" => None,
        value => Some(value.to_string()),
    }
}

fn pane_summary(panes: &[PaneMetadata]) -> Option<String> {
    let labels: Vec<_> = panes
        .iter()
        .map(|pane| match pane.command.as_deref() {
            Some(command) if !command.trim().is_empty() => {
                format!(
                    "{}: {}",
                    sanitize_summary_text(&pane.label),
                    sanitize_summary_text(command)
                )
            }
            _ => sanitize_summary_text(&pane.label),
        })
        .collect();

    if labels.is_empty() {
        None
    } else {
        Some(labels.join(", "))
    }
}

fn panes_for_layout(layout: &str, show_action_bar: bool) -> Vec<PaneMetadata> {
    layout_name(layout)
        .and_then(|name| builtin_layout_panes(&name))
        .map(|panes| filter_action_bar_panes(panes, show_action_bar))
        .unwrap_or_else(|| {
            vec![PaneMetadata {
                id: "pane-shell".to_string(),
                label: "shell".to_string(),
                kind: crate::metadata::PaneKind::Shell,
                command: None,
            }]
        })
}

fn filter_action_bar_panes(panes: Vec<PaneMetadata>, show_action_bar: bool) -> Vec<PaneMetadata> {
    if show_action_bar {
        return panes;
    }

    panes
        .into_iter()
        .filter(|pane| pane.id != "pane-actions")
        .collect()
}

fn layout_name(layout: &str) -> Option<String> {
    Path::new(layout)
        .file_stem()
        .and_then(|value| value.to_str())
        .map(str::to_owned)
}

fn sanitize_summary_text(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn default_action_for(sessions: Vec<WorkspaceSummary>) -> DefaultAction {
    let normal: Vec<_> = sessions
        .iter()
        .filter(|summary| summary.state == ReconciledState::Normal)
        .cloned()
        .collect();

    if normal.len() != sessions.len() && !sessions.is_empty() {
        return DefaultAction::Lobby(sessions);
    }

    match normal.as_slice() {
        [] if sessions.is_empty() => DefaultAction::StartNew,
        [] => DefaultAction::Lobby(sessions),
        [summary] => DefaultAction::Attach(summary.display_name.clone()),
        _ => DefaultAction::Lobby(sessions),
    }
}

#[derive(Debug, Clone)]
struct MetadataEntry {
    path: PathBuf,
    metadata: WorkspaceMetadata,
}

fn current_project_path() -> Option<String> {
    std::env::current_dir()
        .ok()
        .and_then(|path| path_to_string(&path))
}

fn path_to_string(path: &Path) -> Option<String> {
    path.to_str().map(|value| value.to_string())
}

fn state_label(state: &ReconciledState) -> &'static str {
    match state {
        ReconciledState::Normal => "running",
        ReconciledState::ExitedBackendSession => "exited",
        ReconciledState::StaleMetadata => "stale",
        ReconciledState::UnmanagedBackendSession => "unmanaged",
    }
}
