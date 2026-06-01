use crate::backend::SplitDirection;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    OpenActions,
    NewShell,
    RunCommand(Vec<String>),
    Split(SplitDirection),
    ClosePane,
    RenamePane(String),
    Detach,
    Help,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionLabel {
    pub label: &'static str,
    pub description: &'static str,
    pub dangerous: bool,
}

pub fn essential_actions() -> Vec<ActionLabel> {
    vec![
        ActionLabel {
            label: "New shell",
            description: "Open a shell in a new pane",
            dangerous: false,
        },
        ActionLabel {
            label: "Split right",
            description: "Split the active pane to the right",
            dangerous: false,
        },
        ActionLabel {
            label: "Split down",
            description: "Split the active pane downward",
            dangerous: false,
        },
        ActionLabel {
            label: "Close pane",
            description: "Close the active pane",
            dangerous: true,
        },
        ActionLabel {
            label: "Rename pane",
            description: "Change the active pane label",
            dangerous: false,
        },
        ActionLabel {
            label: "Detach",
            description:
                "Leave the workspace running in the background. For now use Zellij Ctrl-o then d",
            dangerous: false,
        },
        ActionLabel {
            label: "Help",
            description: "Show NoMux actions for this workspace",
            dangerous: false,
        },
    ]
}
