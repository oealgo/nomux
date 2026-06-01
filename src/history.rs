use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandHistoryEntry {
    pub label: String,
    pub workspace: String,
    pub command: String,
}

pub fn read_history(path: &Path) -> anyhow::Result<Vec<CommandHistoryEntry>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let bytes = std::fs::read(path)?;
    Ok(serde_json::from_slice(&bytes)?)
}

pub fn append_history(path: &Path, entry: CommandHistoryEntry) -> anyhow::Result<()> {
    let mut entries = read_history(path)?;
    entries.push(entry);
    if entries.len() > 100 {
        let keep_from = entries.len() - 100;
        entries.drain(0..keep_from);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_vec_pretty(&entries)?)?;
    Ok(())
}
