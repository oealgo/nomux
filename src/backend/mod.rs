pub mod zellij;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendSession {
    pub name: String,
    pub attached: Option<bool>,
    pub exited: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDirection {
    Right,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneDirection {
    Right,
    Left,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeAmount {
    Increase,
    Decrease,
}

pub trait Backend {
    fn list_sessions(&self) -> anyhow::Result<Vec<BackendSession>>;
    fn create_session(&self, name: &str, layout: &str, detached: bool) -> anyhow::Result<()>;
    fn attach_session(&self, name: &str) -> anyhow::Result<()>;
    fn kill_session(&self, name: &str) -> anyhow::Result<()>;
    fn split_pane(&self, session: &str, direction: SplitDirection) -> anyhow::Result<()>;
    fn close_active_pane(&self, session: &str) -> anyhow::Result<()>;
    fn rename_active_pane(&self, session: &str, label: &str) -> anyhow::Result<()>;
}
