use crate::{
    backend::{zellij::ZellijBackend, Backend, SplitDirection},
    control::actions::{essential_actions, Action, ActionLabel},
};
use anyhow::{bail, Context};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionOutcome {
    Performed,
    Help(Vec<ActionLabel>),
    Cancelled,
    Unsupported(String),
}

pub trait ActionBackend {
    fn new_shell(&self, session: &str) -> anyhow::Result<()>;
    fn run_command(&self, session: &str, command: &[String]) -> anyhow::Result<()>;
    fn split(&self, session: &str, direction: SplitDirection) -> anyhow::Result<()>;
    fn close_pane(&self, session: &str) -> anyhow::Result<()>;
    fn rename_pane(&self, session: &str, label: &str) -> anyhow::Result<()>;
    fn detach(&self, session: &str) -> anyhow::Result<()>;
}

pub fn execute_action<B: ActionBackend>(
    backend: &B,
    session: &str,
    action: Action,
    confirmed: bool,
) -> anyhow::Result<ActionOutcome> {
    match action {
        Action::OpenActions | Action::Help => Ok(ActionOutcome::Help(essential_actions())),
        Action::Cancel => Ok(ActionOutcome::Cancelled),
        Action::NewShell => {
            backend.new_shell(session)?;
            Ok(ActionOutcome::Performed)
        }
        Action::RunCommand(command) => {
            if command.is_empty() || command.iter().any(|part| part.trim().is_empty()) {
                bail!("command must not be empty");
            }
            backend.run_command(session, &command)?;
            Ok(ActionOutcome::Performed)
        }
        Action::Split(direction) => {
            backend.split(session, direction)?;
            Ok(ActionOutcome::Performed)
        }
        Action::ClosePane => {
            if !confirmed {
                bail!("close pane requires confirmation; rerun with --yes");
            }
            backend.close_pane(session)?;
            Ok(ActionOutcome::Performed)
        }
        Action::RenamePane(label) => {
            if label.trim().is_empty() {
                bail!("pane label must not be empty");
            }
            backend.rename_pane(session, &label)?;
            Ok(ActionOutcome::Performed)
        }
        Action::Detach => match backend.detach(session) {
            Ok(()) => Ok(ActionOutcome::Performed),
            Err(err) => Ok(ActionOutcome::Unsupported(err.to_string())),
        },
    }
}

impl ActionBackend for ZellijBackend {
    fn new_shell(&self, session: &str) -> anyhow::Result<()> {
        self.new_shell_pane(session)
    }

    fn run_command(&self, session: &str, command: &[String]) -> anyhow::Result<()> {
        self.run_command_pane(session, command)
    }

    fn split(&self, session: &str, direction: SplitDirection) -> anyhow::Result<()> {
        self.split_pane(session, direction)
    }

    fn close_pane(&self, session: &str) -> anyhow::Result<()> {
        self.close_active_pane(session)
    }

    fn rename_pane(&self, session: &str, label: &str) -> anyhow::Result<()> {
        self.rename_active_pane(session, label)
    }

    fn detach(&self, session: &str) -> anyhow::Result<()> {
        self.detach_current_client(session)
            .context("detach is not supported by the current Zellij action API")
    }
}
