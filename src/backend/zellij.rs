use super::{Backend, BackendSession, PaneDirection, ResizeAmount, SplitDirection};
use anyhow::Context;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZellijVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZellijCapability {
    ActionDetach,
    ActionSwitchSession,
    ActionListTabs,
    SessionManager,
    LayoutManager,
    MouseResize,
}

impl ZellijVersion {
    pub fn supports(self, capability: ZellijCapability) -> bool {
        match capability {
            ZellijCapability::ActionDetach
            | ZellijCapability::ActionSwitchSession
            | ZellijCapability::ActionListTabs
            | ZellijCapability::SessionManager
            | ZellijCapability::LayoutManager
            | ZellijCapability::MouseResize => self.at_least(0, 44, 0),
        }
    }

    fn at_least(self, major: u32, minor: u32, patch: u32) -> bool {
        (self.major, self.minor, self.patch) >= (major, minor, patch)
    }
}

pub fn parse_zellij_version(output: &str) -> Option<ZellijVersion> {
    let version = output.trim().strip_prefix("zellij ")?;
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts
        .next()
        .and_then(|value| value.split_whitespace().next())
        .and_then(|value| value.parse().ok())?;
    Some(ZellijVersion {
        major,
        minor,
        patch,
    })
}

#[derive(Debug, Clone)]
pub struct ZellijBackend {
    binary: String,
    config: Option<PathBuf>,
}

impl ZellijBackend {
    pub fn new(binary: impl Into<String>) -> Self {
        Self {
            binary: binary.into(),
            config: None,
        }
    }

    pub fn with_config(binary: impl Into<String>, config: impl Into<PathBuf>) -> Self {
        Self {
            binary: binary.into(),
            config: Some(config.into()),
        }
    }

    pub fn version(&self) -> anyhow::Result<String> {
        let output = self.command().arg("--version").output()?;
        if !output.status.success() {
            anyhow::bail!("zellij --version exited with {}", output.status);
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    pub fn parsed_version(&self) -> anyhow::Result<Option<ZellijVersion>> {
        Ok(parse_zellij_version(&self.version()?))
    }

    pub fn supports(&self, capability: ZellijCapability) -> anyhow::Result<bool> {
        Ok(self
            .parsed_version()?
            .map(|version| version.supports(capability))
            .unwrap_or(false))
    }

    pub fn new_shell_pane(&self, _session: &str) -> anyhow::Result<()> {
        let status = self.command().args(["action", "new-pane"]).status()?;
        if !status.success() {
            anyhow::bail!("zellij action new-pane exited with {status}");
        }
        Ok(())
    }

    pub fn run_command_pane(&self, _session: &str, command: &[String]) -> anyhow::Result<()> {
        if command.is_empty() {
            anyhow::bail!("command must not be empty");
        }

        let status = self
            .command()
            .args(["action", "new-pane", "--"])
            .args(command)
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action new-pane command exited with {status}");
        }
        Ok(())
    }

    pub fn switch_session(&self, backend_session: &str) -> anyhow::Result<()> {
        let status = self
            .command()
            .args(["action", "switch-session", backend_session])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action switch-session exited with {status}");
        }
        Ok(())
    }

    pub fn open_native_session_manager(&self, _session: &str) -> anyhow::Result<()> {
        let status = self
            .command()
            .args([
                "action",
                "launch-or-focus-plugin",
                "--floating",
                "--move-to-focused-tab",
                "zellij:session-manager",
            ])
            .status()?;
        if !status.success() {
            anyhow::bail!(
                "zellij session manager could not be opened with launch-or-focus-plugin; use Ctrl-o then w in Zellij"
            );
        }
        Ok(())
    }

    pub fn open_native_layout_manager(&self, _session: &str) -> anyhow::Result<()> {
        let status = self
            .command()
            .args([
                "action",
                "launch-or-focus-plugin",
                "--floating",
                "--move-to-focused-tab",
                "zellij:layout-manager",
            ])
            .status()?;
        if !status.success() {
            anyhow::bail!(
                "zellij layout manager could not be opened with launch-or-focus-plugin; use Ctrl-o then l in Zellij if your Zellij version supports it"
            );
        }
        Ok(())
    }

    pub fn detach_current_client(&self, _session: &str) -> anyhow::Result<()> {
        let status = self.command().args(["action", "detach"]).status()?;
        if !status.success() {
            anyhow::bail!(
                "zellij action detach exited with {status}; if this Zellij version does not support action detach, use the native detach keybinding"
            );
        }
        Ok(())
    }

    pub fn resize_active_pane(
        &self,
        _session: &str,
        amount: ResizeAmount,
        direction: Option<PaneDirection>,
    ) -> anyhow::Result<()> {
        let mut command = self.command();
        command.args(["action", "resize", resize_amount_arg(amount)]);
        if let Some(direction) = direction {
            command.arg(pane_direction_arg(direction));
        }

        let status = command.status()?;
        if !status.success() {
            anyhow::bail!("zellij action resize exited with {status}");
        }
        Ok(())
    }

    pub fn toggle_active_pane_zoom(&self, _session: &str) -> anyhow::Result<()> {
        let status = self
            .command()
            .args(["action", "toggle-fullscreen"])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action toggle-fullscreen exited with {status}");
        }
        Ok(())
    }

    pub fn focus_next_active_pane(&self, _session: &str) -> anyhow::Result<()> {
        let status = self
            .command()
            .args(["action", "focus-next-pane"])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action focus-next-pane exited with {status}");
        }
        Ok(())
    }

    pub fn focus_previous_active_pane(&self, _session: &str) -> anyhow::Result<()> {
        let status = self
            .command()
            .args(["action", "focus-previous-pane"])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action focus-previous-pane exited with {status}");
        }
        Ok(())
    }

    pub fn move_focus_to_pane(
        &self,
        _session: &str,
        direction: PaneDirection,
    ) -> anyhow::Result<()> {
        let status = self
            .command()
            .args(["action", "move-focus", pane_direction_arg(direction)])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action move-focus exited with {status}");
        }
        Ok(())
    }

    pub fn override_active_tab_layout(
        &self,
        _session: &str,
        layout: &Path,
        retain_existing_terminal_panes: bool,
    ) -> anyhow::Result<()> {
        if !self.supports_override_layout()? {
            anyhow::bail!(
                "this Zellij version does not support runtime layout override; use `nomux action layouts` for layout help, `zellij action next-swap-layout` where swap layouts are configured, or upgrade Zellij"
            );
        }

        let mut command = self.command();
        command.args([
            "action",
            "override-layout",
            layout.to_str().context("layout path must be utf-8")?,
        ]);
        if retain_existing_terminal_panes {
            command.arg("--retain-existing-terminal-panes");
        }
        let status = command.arg("--apply-only-to-active-tab").status()?;
        if !status.success() {
            anyhow::bail!("zellij action override-layout exited with {status}");
        }
        Ok(())
    }

    pub fn new_active_tab(&self, _session: &str) -> anyhow::Result<()> {
        let status = self.command().args(["action", "new-tab"]).status()?;
        if !status.success() {
            anyhow::bail!("zellij action new-tab exited with {status}");
        }
        Ok(())
    }

    pub fn new_active_tab_with_layout(&self, _session: &str, layout: &Path) -> anyhow::Result<()> {
        let status = self
            .command()
            .args(["action", "new-tab", "--layout"])
            .arg(layout)
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action new-tab --layout exited with {status}");
        }
        Ok(())
    }

    pub fn go_to_next_tab(&self, _session: &str) -> anyhow::Result<()> {
        let status = self.command().args(["action", "go-to-next-tab"]).status()?;
        if !status.success() {
            anyhow::bail!("zellij action go-to-next-tab exited with {status}");
        }
        Ok(())
    }

    pub fn go_to_previous_tab(&self, _session: &str) -> anyhow::Result<()> {
        let status = self
            .command()
            .args(["action", "go-to-previous-tab"])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action go-to-previous-tab exited with {status}");
        }
        Ok(())
    }

    pub fn list_tabs_json(&self) -> anyhow::Result<String> {
        let output = self
            .command()
            .args(["action", "list-tabs", "--json"])
            .output()?;
        if !output.status.success() {
            anyhow::bail!(
                "zellij action list-tabs --json exited with {}",
                output.status
            );
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    pub fn go_to_tab(&self, one_based_tab: usize) -> anyhow::Result<()> {
        let status = self
            .command()
            .args(["action", "go-to-tab", &one_based_tab.to_string()])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action go-to-tab exited with {status}");
        }
        Ok(())
    }

    pub fn close_active_tab(&self, _session: &str) -> anyhow::Result<()> {
        let status = self.command().args(["action", "close-tab"]).status()?;
        if !status.success() {
            anyhow::bail!("zellij action close-tab exited with {status}");
        }
        Ok(())
    }

    pub fn close_tab_by_id(&self, tab_id: usize) -> anyhow::Result<()> {
        let status = self
            .command()
            .args(["action", "close-tab-by-id", &tab_id.to_string()])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action close-tab-by-id exited with {status}");
        }
        Ok(())
    }

    pub fn rename_active_tab(&self, _session: &str, label: &str) -> anyhow::Result<()> {
        let status = self
            .command()
            .args(["action", "rename-tab", label])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action rename-tab exited with {status}");
        }
        Ok(())
    }

    fn supports_override_layout(&self) -> anyhow::Result<bool> {
        let output = self.command().args(["action", "--help"]).output()?;
        if !output.status.success() {
            anyhow::bail!("zellij action --help exited with {}", output.status);
        }
        Ok(String::from_utf8_lossy(&output.stdout).contains("override-layout"))
    }

    fn command(&self) -> Command {
        let mut command = Command::new(&self.binary);
        if let Some(config) = &self.config {
            command.arg("--config").arg(config);
        }
        command
    }
}

fn resize_amount_arg(amount: ResizeAmount) -> &'static str {
    match amount {
        ResizeAmount::Increase => "increase",
        ResizeAmount::Decrease => "decrease",
    }
}

fn pane_direction_arg(direction: PaneDirection) -> &'static str {
    match direction {
        PaneDirection::Right => "right",
        PaneDirection::Left => "left",
        PaneDirection::Up => "up",
        PaneDirection::Down => "down",
    }
}

impl Backend for ZellijBackend {
    fn list_sessions(&self) -> anyhow::Result<Vec<BackendSession>> {
        let output = self
            .command()
            .args(["list-sessions", "--no-formatting"])
            .output()?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !output.status.success() {
            if is_no_active_sessions_output(&stdout) || is_no_active_sessions_output(&stderr) {
                return Ok(Vec::new());
            }
            anyhow::bail!("zellij list-sessions exited with {}", output.status);
        }
        Ok(parse_list_sessions(&stdout))
    }

    fn create_session(&self, name: &str, layout: &str, detached: bool) -> anyhow::Result<()> {
        let mut command = self.command();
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
        let status = self.command().args(["attach", name]).status()?;
        if !status.success() {
            anyhow::bail!("zellij attach exited with {status}");
        }
        Ok(())
    }

    fn kill_session(&self, name: &str) -> anyhow::Result<()> {
        let status = self.command().args(["kill-session", name]).status()?;
        if !status.success() {
            anyhow::bail!("zellij kill-session exited with {status}");
        }
        Ok(())
    }

    fn split_pane(&self, _session: &str, direction: SplitDirection) -> anyhow::Result<()> {
        let direction = match direction {
            SplitDirection::Right => "right",
            SplitDirection::Down => "down",
        };
        let status = self
            .command()
            .args(["action", "new-pane", "--direction", direction])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action new-pane exited with {status}");
        }
        Ok(())
    }

    fn close_active_pane(&self, _session: &str) -> anyhow::Result<()> {
        let status = self.command().args(["action", "close-pane"]).status()?;
        if !status.success() {
            anyhow::bail!("zellij action close-pane exited with {status}");
        }
        Ok(())
    }

    fn rename_active_pane(&self, _session: &str, label: &str) -> anyhow::Result<()> {
        let status = self
            .command()
            .args(["action", "rename-pane", label])
            .status()?;
        if !status.success() {
            anyhow::bail!("zellij action rename-pane exited with {status}");
        }
        Ok(())
    }
}

pub fn parse_list_sessions(stdout: &str) -> Vec<BackendSession> {
    stdout
        .lines()
        .map(strip_ansi)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let exited = line.contains("(EXITED - attach to resurrect)");
            BackendSession {
                name: line
                    .split_whitespace()
                    .next()
                    .unwrap_or(line.as_str())
                    .to_string(),
                attached: None,
                exited,
            }
        })
        .collect()
}

fn is_no_active_sessions_output(stdout: &str) -> bool {
    stdout
        .trim()
        .eq_ignore_ascii_case("No active zellij sessions found.")
}

fn strip_ansi(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if ('@'..='~').contains(&next) {
                    break;
                }
            }
        } else {
            output.push(ch);
        }
    }
    output
}
