use crate::{
    backend::{zellij::ZellijBackend, Backend, PaneDirection, ResizeAmount, SplitDirection},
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
    fn open_native_session_manager(&self, session: &str) -> anyhow::Result<()>;
    fn open_native_layout_manager(&self, session: &str) -> anyhow::Result<()>;
    fn new_shell(&self, session: &str) -> anyhow::Result<()>;
    fn run_command(&self, session: &str, command: &[String]) -> anyhow::Result<()>;
    fn split(&self, session: &str, direction: SplitDirection) -> anyhow::Result<()>;
    fn resize_pane(
        &self,
        session: &str,
        amount: ResizeAmount,
        direction: Option<PaneDirection>,
    ) -> anyhow::Result<()>;
    fn toggle_zoom(&self, session: &str) -> anyhow::Result<()>;
    fn focus_next_pane(&self, session: &str) -> anyhow::Result<()>;
    fn focus_previous_pane(&self, session: &str) -> anyhow::Result<()>;
    fn move_focus(&self, session: &str, direction: PaneDirection) -> anyhow::Result<()>;
    fn close_pane(&self, session: &str) -> anyhow::Result<()>;
    fn rename_pane(&self, session: &str, label: &str) -> anyhow::Result<()>;
    fn new_tab(&self, session: &str) -> anyhow::Result<()>;
    fn next_tab(&self, session: &str) -> anyhow::Result<()>;
    fn previous_tab(&self, session: &str) -> anyhow::Result<()>;
    fn close_tab(&self, session: &str) -> anyhow::Result<()>;
    fn rename_tab(&self, session: &str, label: &str) -> anyhow::Result<()>;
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
        Action::OpenNativeSessionManager => {
            backend.open_native_session_manager(session)?;
            Ok(ActionOutcome::Performed)
        }
        Action::OpenNativeLayoutManager => {
            backend.open_native_layout_manager(session)?;
            Ok(ActionOutcome::Performed)
        }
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
        Action::Resize { amount, direction } => {
            backend.resize_pane(session, amount, direction)?;
            Ok(ActionOutcome::Performed)
        }
        Action::ToggleZoom => {
            backend.toggle_zoom(session)?;
            Ok(ActionOutcome::Performed)
        }
        Action::FocusNextPane => {
            backend.focus_next_pane(session)?;
            Ok(ActionOutcome::Performed)
        }
        Action::FocusPreviousPane => {
            backend.focus_previous_pane(session)?;
            Ok(ActionOutcome::Performed)
        }
        Action::MoveFocus(direction) => {
            backend.move_focus(session, direction)?;
            Ok(ActionOutcome::Performed)
        }
        Action::ClosePane => {
            if !confirmed {
                bail!(
                    "refusing to close the focused pane\nThis may terminate the command running in that pane.\nConfirm with: nomux action close-pane --yes"
                );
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
        Action::NewTab => {
            backend.new_tab(session)?;
            Ok(ActionOutcome::Performed)
        }
        Action::NextTab => {
            backend.next_tab(session)?;
            Ok(ActionOutcome::Performed)
        }
        Action::PreviousTab => {
            backend.previous_tab(session)?;
            Ok(ActionOutcome::Performed)
        }
        Action::CloseTab => {
            if !confirmed {
                bail!(
                    "refusing to close the current tab\nThis may terminate commands in that tab.\nConfirm with: nomux action close-tab --yes"
                );
            }
            backend.close_tab(session)?;
            Ok(ActionOutcome::Performed)
        }
        Action::RenameTab(label) => {
            if label.trim().is_empty() {
                bail!("tab label must not be empty");
            }
            backend.rename_tab(session, &label)?;
            Ok(ActionOutcome::Performed)
        }
        Action::Detach => match backend.detach(session) {
            Ok(()) => Ok(ActionOutcome::Performed),
            Err(err) => Ok(ActionOutcome::Unsupported(err.to_string())),
        },
    }
}

impl ActionBackend for ZellijBackend {
    fn open_native_session_manager(&self, session: &str) -> anyhow::Result<()> {
        self.open_native_session_manager(session)
    }

    fn open_native_layout_manager(&self, session: &str) -> anyhow::Result<()> {
        self.open_native_layout_manager(session)
    }

    fn new_shell(&self, session: &str) -> anyhow::Result<()> {
        self.new_shell_pane(session)
    }

    fn run_command(&self, session: &str, command: &[String]) -> anyhow::Result<()> {
        self.run_command_pane(session, command)
    }

    fn split(&self, session: &str, direction: SplitDirection) -> anyhow::Result<()> {
        self.split_pane(session, direction)
    }

    fn resize_pane(
        &self,
        session: &str,
        amount: ResizeAmount,
        direction: Option<PaneDirection>,
    ) -> anyhow::Result<()> {
        self.resize_active_pane(session, amount, direction)
    }

    fn toggle_zoom(&self, session: &str) -> anyhow::Result<()> {
        self.toggle_active_pane_zoom(session)
    }

    fn focus_next_pane(&self, session: &str) -> anyhow::Result<()> {
        self.focus_next_active_pane(session)
    }

    fn focus_previous_pane(&self, session: &str) -> anyhow::Result<()> {
        self.focus_previous_active_pane(session)
    }

    fn move_focus(&self, session: &str, direction: PaneDirection) -> anyhow::Result<()> {
        self.move_focus_to_pane(session, direction)
    }

    fn close_pane(&self, session: &str) -> anyhow::Result<()> {
        self.close_active_pane(session)
    }

    fn rename_pane(&self, session: &str, label: &str) -> anyhow::Result<()> {
        self.rename_active_pane(session, label)
    }

    fn new_tab(&self, session: &str) -> anyhow::Result<()> {
        self.new_active_tab(session)
    }

    fn next_tab(&self, session: &str) -> anyhow::Result<()> {
        self.go_to_next_tab(session)
    }

    fn previous_tab(&self, session: &str) -> anyhow::Result<()> {
        self.go_to_previous_tab(session)
    }

    fn close_tab(&self, session: &str) -> anyhow::Result<()> {
        self.close_active_tab(session)
    }

    fn rename_tab(&self, session: &str, label: &str) -> anyhow::Result<()> {
        self.rename_active_tab(session, label)
    }

    fn detach(&self, session: &str) -> anyhow::Result<()> {
        self.detach_current_client(session)
            .context("detach is not supported by the current Zellij action API")
    }
}
