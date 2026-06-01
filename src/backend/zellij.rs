use super::{Backend, BackendSession, SplitDirection};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct ZellijBackend {
    binary: String,
}

impl ZellijBackend {
    pub fn new(binary: impl Into<String>) -> Self {
        Self {
            binary: binary.into(),
        }
    }

    pub fn version(&self) -> anyhow::Result<String> {
        let output = Command::new(&self.binary).arg("--version").output()?;
        if !output.status.success() {
            anyhow::bail!("zellij --version exited with {}", output.status);
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}

impl Backend for ZellijBackend {
    fn list_sessions(&self) -> anyhow::Result<Vec<BackendSession>> {
        let output = Command::new(&self.binary).arg("list-sessions").output()?;
        if !output.status.success() {
            anyhow::bail!("zellij list-sessions exited with {}", output.status);
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| BackendSession {
                name: line.split_whitespace().next().unwrap_or(line).to_string(),
                attached: None,
            })
            .collect())
    }

    fn create_session(&self, name: &str, layout: &str, detached: bool) -> anyhow::Result<()> {
        let mut command = Command::new(&self.binary);
        command.args(["--layout", layout, "attach"]);
        if detached {
            command.arg("--create-background");
        } else {
            command.arg("--create");
        }
        command.arg(name);

        let status = command.status()?;
        if !status.success() {
            anyhow::bail!("zellij create session exited with {status}");
        }
        Ok(())
    }

    fn attach_session(&self, name: &str) -> anyhow::Result<()> {
        let status = Command::new(&self.binary).args(["attach", name]).status()?;
        if !status.success() {
            anyhow::bail!("zellij attach exited with {status}");
        }
        Ok(())
    }

    fn kill_session(&self, name: &str) -> anyhow::Result<()> {
        let status = Command::new(&self.binary)
            .args(["kill-session", name])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij kill-session exited with {status}");
        }
        Ok(())
    }

    fn split_pane(&self, _session: &str, _direction: SplitDirection) -> anyhow::Result<()> {
        anyhow::bail!("split pane requires Phase 0B control mechanism")
    }

    fn close_active_pane(&self, _session: &str) -> anyhow::Result<()> {
        anyhow::bail!("close pane requires Phase 0B control mechanism")
    }

    fn rename_active_pane(&self, _session: &str, _label: &str) -> anyhow::Result<()> {
        anyhow::bail!("rename pane requires Phase 0B control mechanism")
    }
}
