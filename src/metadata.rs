use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceMetadata {
    pub schema_version: u32,
    pub id: Uuid,
    pub display_name: String,
    pub backend: String,
    pub backend_session: String,
    pub project_path: Option<String>,
    pub branch: Option<String>,
    pub layout: String,
    pub created_at: String,
    pub updated_at: String,
    pub panes: Vec<PaneMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PaneMetadata {
    pub id: String,
    pub label: String,
    pub kind: PaneKind,
    pub command: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PaneKind {
    Shell,
    Command,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconciledState {
    Normal,
    ExitedBackendSession,
    StaleMetadata,
    UnmanagedBackendSession,
}

impl WorkspaceMetadata {
    pub fn new(display_name: String, project_path: Option<String>, layout: String) -> Self {
        let id = Uuid::new_v4();
        let backend_session = format!("nomux-{id}");
        let timestamp = current_timestamp();
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            id,
            display_name,
            backend: "zellij".to_string(),
            backend_session,
            project_path,
            branch: None,
            layout,
            created_at: timestamp.clone(),
            updated_at: timestamp,
            panes: vec![PaneMetadata {
                id: "pane-shell".to_string(),
                label: "shell".to_string(),
                kind: PaneKind::Shell,
                command: None,
            }],
        }
    }

    pub fn mark_used_now(&mut self) {
        self.updated_at = current_timestamp();
    }
}

pub fn current_timestamp() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    format!("unix:{seconds}")
}

pub fn write_metadata(path: &Path, metadata: &WorkspaceMetadata) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_vec_pretty(metadata)?)?;
    Ok(())
}

pub fn read_metadata(path: &Path) -> anyhow::Result<WorkspaceMetadata> {
    let bytes = fs::read(path)?;
    let value: serde_json::Value = serde_json::from_slice(&bytes)?;
    let schema_version = value
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0);

    match schema_version {
        version if version == CURRENT_SCHEMA_VERSION as u64 => Ok(serde_json::from_value(value)?),
        0 => migrate_schema_zero(value),
        other => anyhow::bail!("unsupported metadata schema version {other}"),
    }
}

pub fn reconcile(metadata_exists: bool, backend_exists: bool) -> ReconciledState {
    match (metadata_exists, backend_exists) {
        (true, true) => ReconciledState::Normal,
        (true, false) => ReconciledState::StaleMetadata,
        (false, true) => ReconciledState::UnmanagedBackendSession,
        (false, false) => ReconciledState::StaleMetadata,
    }
}

fn migrate_schema_zero(value: serde_json::Value) -> anyhow::Result<WorkspaceMetadata> {
    #[derive(Deserialize)]
    struct SchemaZeroMetadata {
        id: Uuid,
        display_name: String,
        backend_session: String,
        layout: String,
    }

    let legacy: SchemaZeroMetadata = serde_json::from_value(value)?;
    Ok(WorkspaceMetadata {
        schema_version: CURRENT_SCHEMA_VERSION,
        id: legacy.id,
        display_name: legacy.display_name,
        backend: "zellij".to_string(),
        backend_session: legacy.backend_session,
        project_path: None,
        branch: None,
        layout: legacy.layout,
        created_at: "1970-01-01T00:00:00Z".to_string(),
        updated_at: "1970-01-01T00:00:00Z".to_string(),
        panes: vec![PaneMetadata {
            id: "pane-shell".to_string(),
            label: "shell".to_string(),
            kind: PaneKind::Shell,
            command: None,
        }],
    })
}
