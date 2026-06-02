use crate::backend::{PaneDirection, ResizeAmount, SplitDirection};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    OpenActions,
    NewShell,
    RunCommand(Vec<String>),
    Split(SplitDirection),
    Resize {
        amount: ResizeAmount,
        direction: Option<PaneDirection>,
    },
    ToggleZoom,
    FocusNextPane,
    FocusPreviousPane,
    MoveFocus(PaneDirection),
    ClosePane,
    RenamePane(String),
    NewTab,
    NextTab,
    PreviousTab,
    CloseTab,
    RenameTab(String),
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
            label: "Focus next",
            description: "Move focus to the next pane",
            dangerous: false,
        },
        ActionLabel {
            label: "Zoom pane",
            description: "Toggle fullscreen zoom for the active pane",
            dangerous: false,
        },
        ActionLabel {
            label: "Resize pane",
            description: "Resize the active pane",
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
            label: "New tab",
            description: "Open a new tab",
            dangerous: false,
        },
        ActionLabel {
            label: "Next tab",
            description: "Switch to the next tab",
            dangerous: false,
        },
        ActionLabel {
            label: "Previous tab",
            description: "Switch to the previous tab",
            dangerous: false,
        },
        ActionLabel {
            label: "Close tab",
            description: "Close the current tab",
            dangerous: true,
        },
        ActionLabel {
            label: "Rename tab",
            description: "Change the current tab label",
            dangerous: false,
        },
        ActionLabel {
            label: "Detach",
            description: "Leave the workspace running in the background with F10 in NoMux sessions",
            dangerous: false,
        },
        ActionLabel {
            label: "Help",
            description: "Show NoMux actions for this workspace",
            dangerous: false,
        },
    ]
}
